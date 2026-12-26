#![forbid(unsafe_code)]
//! Cross-platform (Windows, macOS, Linux, WASM) SFNT TrueType/OpenType font registry,
//! external `SharedFontDb` injection trait (host office shell integration), dynamic environment-driven
//! font directory resolver (zero hardcoded personal paths), CJK/Symbol fallback chain,
//! and 32-bit packed Glyph Outline CSE key.

use crate::fallback_glyphs::{emit_fallback_glyph_normalized, fallback_advance_norm, is_wide_cjk};
use crate::gsub_shaper::ArabicJoinForm;
use crate::sfnt::SfntFont;
use pptx5_geom::{ArenaPathRef, PathArena};
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// External host-injected font database trait (e.g., host office shell `shared_font_db`),
/// allowing zero-I/O shared font resolution across multiple engine workers.
pub trait SharedFontDb: Send + Sync {
    fn query_font(&self, family: &str, bold: bool, italic: bool) -> Option<(Arc<[u8]>, usize)>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct GlyphCacheKey(pub u32);

impl GlyphCacheKey {
    #[inline(always)]
    pub const fn sfnt(font_id: u16, glyph_id: u16) -> Self {
        Self(((font_id as u32) << 16) | (glyph_id as u32))
    }

    #[inline(always)]
    pub const fn fallback(ch: char) -> Self {
        let cp = ch as u32;
        let folded = ((cp ^ (cp >> 16)) & 0xFFFF) as u16;
        Self(0xFFFF_0000 | (folded as u32))
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ResolvedGlyphMetrics {
    pub cache_key: GlyphCacheKey,
    pub font_id: Option<u16>,
    pub glyph_id: u16,
    pub advance_norm: f64,
    pub ascender_norm: f64,
    pub descender_norm: f64,
    pub line_gap_norm: f64,
    pub underline_pos_norm: f64,
    pub underline_thick_norm: f64,
    pub strike_pos_norm: f64,
    pub strike_thick_norm: f64,
    pub synthetic_bold: bool,
    pub synthetic_italic: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum LogicalFamily {
    Calibri,
    Sans,
    Serif,
    Mono,
    Symbol,
    Cjk,
}

struct LoadedFontEntry {
    font: SfntFont,
    family_hint: String,
    is_bold_face: bool,
    is_italic_face: bool,
    from_filesystem: bool,
}

pub struct FontRegistry {
    entries: Vec<LoadedFontEntry>,
    path_to_id: HashMap<String, u16>,
    raw_file_cache: HashMap<String, Arc<[u8]>>,
    named_faces: HashMap<String, [Option<u16>; 4]>,
    slot_cache: HashMap<(LogicalFamily, bool, bool), Option<u16>>,
    search_dirs: Vec<PathBuf>,
    isolated: bool,
    shared_db: Option<Arc<dyn SharedFontDb>>,
    symbol_fallback: Option<u16>,
    unicode_sym_fallback: Option<u16>,
    cjk_fallback: Option<u16>,
}

impl Default for FontRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[inline]
fn normalize_family_key(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for ch in name.trim().chars() {
        if !ch.is_whitespace() && ch != '-' && ch != '_' {
            out.push(ch.to_ascii_lowercase());
        }
    }
    out
}

fn discover_env_font_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(raw) = env::var_os("PPTX5_FONT_DIR") {
        for p in env::split_paths(&raw) {
            if !p.as_os_str().is_empty() && !dirs.contains(&p) {
                dirs.push(p);
            }
        }
    }
    dirs
}

fn discover_platform_font_dirs() -> Vec<PathBuf> {
    let mut dirs = discover_env_font_dirs();
    let mut push_unique = |p: PathBuf| {
        if !dirs.contains(&p) {
            dirs.push(p);
        }
    };

    // Windows system and per-user font directories
    if let Some(windir) = env::var_os("SystemRoot").or_else(|| env::var_os("WINDIR")) {
        push_unique(PathBuf::from(windir).join("Fonts"));
    }
    push_unique(PathBuf::from(r"C:\Windows\Fonts"));
    if let Some(local_appdata) = env::var_os("LOCALAPPDATA") {
        push_unique(
            PathBuf::from(local_appdata)
                .join("Microsoft")
                .join("Windows")
                .join("Fonts"),
        );
    }

    // XDG / Linux / macOS user font directories via $XDG_DATA_HOME and $HOME (zero hardcoded usernames)
    if let Some(xdg) = env::var_os("XDG_DATA_HOME") {
        push_unique(PathBuf::from(xdg).join("fonts"));
    }
    if let Some(home) = env::var_os("HOME").or_else(|| env::var_os("USERPROFILE")) {
        let home_pb = PathBuf::from(home);
        push_unique(home_pb.join(".local").join("share").join("fonts"));
        push_unique(home_pb.join(".fonts"));
        push_unique(home_pb.join("Library").join("Fonts"));
    }

    // Standard macOS and Linux system directories
    for sys in &[
        "/System/Library/Fonts/Supplemental",
        "/System/Library/Fonts",
        "/Library/Fonts",
        "/usr/share/fonts/truetype/crosextra",
        "/usr/share/fonts/truetype/liberation2",
        "/usr/share/fonts/truetype/liberation",
        "/usr/share/fonts/truetype/dejavu",
        "/usr/share/fonts/opentype/noto",
        "/usr/share/fonts/truetype/noto",
        "/usr/share/fonts/truetype/droid",
        "/usr/local/share/fonts",
        "/usr/share/fonts",
    ] {
        push_unique(PathBuf::from(sys));
    }

    // Bundled OFL reference fonts (cross-platform fallback when host fonts are absent).
    // Only runtime-relative locations are probed so release binaries never embed build paths.
    push_unique(PathBuf::from("assets").join("fonts"));
    if let Ok(exe) = env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            // `<root>/assets/fonts` next to the executable or up to three levels above it
            // (covers `<root>/target/<profile>/deps/<binary>` without a compile-time path).
            for dir in exe_dir.ancestors().take(4) {
                push_unique(dir.join("assets").join("fonts"));
            }
        }
    }

    dirs
}

impl FontRegistry {
    pub fn new() -> Self {
        let mut reg = Self {
            entries: Vec::new(),
            path_to_id: HashMap::new(),
            raw_file_cache: HashMap::new(),
            named_faces: HashMap::new(),
            slot_cache: HashMap::new(),
            search_dirs: discover_platform_font_dirs(),
            isolated: false,
            shared_db: None,
            symbol_fallback: None,
            unicode_sym_fallback: None,
            cjk_fallback: None,
        };
        reg.init_default_fallbacks();
        reg
    }

    /// Creates a font registry with filesystem probing disabled.
    ///
    /// Only fonts supplied via [`Self::register_font_bytes`], [`Self::register_font_arc`], or
    /// [`Self::set_shared_font_db`] (plus embedded presentation fonts) are resolved; neither
    /// environment variables nor OS font directories are touched.
    pub fn new_isolated() -> Self {
        Self {
            entries: Vec::new(),
            path_to_id: HashMap::new(),
            raw_file_cache: HashMap::new(),
            named_faces: HashMap::new(),
            slot_cache: HashMap::new(),
            search_dirs: Vec::new(),
            isolated: true,
            shared_db: None,
            symbol_fallback: None,
            unicode_sym_fallback: None,
            cjk_fallback: None,
        }
    }

    pub fn with_shared_font_db(db: Arc<dyn SharedFontDb>) -> Self {
        let mut reg = Self::new();
        reg.set_shared_font_db(db);
        reg
    }

    /// Creates an isolated font registry backed exclusively by a host [`SharedFontDb`]
    /// (zero filesystem probing).
    pub fn with_isolated_shared_font_db(db: Arc<dyn SharedFontDb>) -> Self {
        let mut reg = Self::new_isolated();
        reg.set_shared_font_db(db);
        reg
    }

    /// Returns `true` when filesystem font probing is disabled.
    #[inline]
    pub const fn is_isolated(&self) -> bool {
        self.isolated
    }

    /// Enables or disables isolated mode (no filesystem font probing).
    ///
    /// Switching isolated mode on clears all filesystem search paths and evicts any previously
    /// disk-loaded fallback slots while retaining fonts registered in memory or through
    /// [`SharedFontDb`].
    pub fn set_isolated_fonts(&mut self, isolated: bool) {
        if isolated {
            self.isolated = true;
            self.search_dirs.clear();
            self.path_to_id.clear();
            self.raw_file_cache.clear();
            self.slot_cache.clear();
            let entries = &self.entries;
            let is_fs = |id: u16| {
                entries
                    .get(id as usize)
                    .map(|e| e.from_filesystem)
                    .unwrap_or(true)
            };
            if self.symbol_fallback.is_some_and(is_fs) {
                self.symbol_fallback = None;
            }
            if self.unicode_sym_fallback.is_some_and(is_fs) {
                self.unicode_sym_fallback = None;
            }
            if self.cjk_fallback.is_some_and(is_fs) {
                self.cjk_fallback = None;
            }
            for slots in self.named_faces.values_mut() {
                for slot in slots.iter_mut() {
                    if slot.is_some_and(is_fs) {
                        *slot = None;
                    }
                }
            }
            self.named_faces
                .retain(|_, slots| slots.iter().any(Option::is_some));
            for (idx, entry) in self.entries.iter().enumerate() {
                if entry.from_filesystem {
                    continue;
                }
                let id = idx as u16;
                match Self::classify_family(&entry.family_hint) {
                    LogicalFamily::Cjk if self.cjk_fallback.is_none() => {
                        self.cjk_fallback = Some(id);
                    }
                    LogicalFamily::Symbol if self.symbol_fallback.is_none() => {
                        self.symbol_fallback = Some(id);
                    }
                    _ if self.unicode_sym_fallback.is_none() => {
                        self.unicode_sym_fallback = Some(id);
                    }
                    _ => {}
                }
            }
        } else if self.isolated {
            self.isolated = false;
            self.search_dirs = discover_platform_font_dirs();
            self.slot_cache.clear();
            self.init_default_fallbacks();
        }
    }

    pub fn set_shared_font_db(&mut self, db: Arc<dyn SharedFontDb>) {
        self.shared_db = Some(db);
        self.slot_cache.clear();
    }

    /// Returns the loaded [`SfntFont`] for a resolved font id, if present and permitted by
    /// the current isolation mode.
    #[inline]
    pub fn font_by_id(&self, font_id: u16) -> Option<&SfntFont> {
        let entry = self.entries.get(font_id as usize)?;
        if self.isolated && entry.from_filesystem {
            return None;
        }
        Some(&entry.font)
    }

    /// Returns the registered family hint for `font_id`, if any.
    #[inline]
    pub fn font_family_hint(&self, font_id: u16) -> Option<&str> {
        let entry = self.entries.get(font_id as usize)?;
        if self.isolated && entry.from_filesystem {
            return None;
        }
        Some(entry.family_hint.as_str())
    }

    /// Number of active font faces currently loaded in this registry (excluding evicted
    /// filesystem faces when isolated).
    pub fn active_font_count(&self) -> usize {
        self.entries
            .iter()
            .filter(|e| !(self.isolated && e.from_filesystem))
            .count()
    }

    fn init_default_fallbacks(&mut self) {
        self.symbol_fallback = self.try_load_filenames(&[
            ("Wingdings.ttf", 0, false, false),
            ("wingding.ttf", 0, false, false),
            ("Symbol.ttf", 0, false, false),
            ("symbol.ttf", 0, false, false),
        ]);
        self.unicode_sym_fallback = self.try_load_filenames(&[
            ("DejaVuMathTeXGyre.ttf", 0, false, false),
            ("DejaVuSans.ttf", 0, false, false),
            ("Arial Unicode.ttf", 0, false, false),
            ("arialuni.ttf", 0, false, false),
            ("segoeui.ttf", 0, false, false),
            ("Arial.ttf", 0, false, false),
            ("arial.ttf", 0, false, false),
            ("Carlito-Regular.ttf", 0, false, false),
        ]);
        self.cjk_fallback = self.try_load_filenames(&[
            ("NotoSansCJK-Regular.ttc", 1, false, false),
            ("malgun.ttf", 0, false, false),
            ("msyh.ttc", 0, false, false),
            ("meiryo.ttc", 0, false, false),
            ("AppleSDGothicNeo.ttc", 0, false, false),
            ("Arial Unicode.ttf", 0, false, false),
            ("DroidSansFallbackFull.ttf", 0, false, false),
        ]);
    }

    pub fn register_font_arc(
        &mut self,
        family_hint: &str,
        face_index: usize,
        is_bold_face: bool,
        is_italic_face: bool,
        arc: Arc<[u8]>,
    ) -> Option<u16> {
        let parsed = SfntFont::parse(arc, face_index)?;
        if self.entries.len() >= 0xFFFE {
            return None;
        }
        let id = self.entries.len() as u16;
        self.entries.push(LoadedFontEntry {
            font: parsed,
            family_hint: family_hint.to_string(),
            is_bold_face,
            is_italic_face,
            from_filesystem: false,
        });
        let slot_idx = (is_bold_face as usize) | ((is_italic_face as usize) << 1);
        let norm_key = normalize_family_key(family_hint);
        if !norm_key.is_empty() {
            let slots = self
                .named_faces
                .entry(norm_key.clone())
                .or_insert([None; 4]);
            slots[slot_idx] = Some(id);
        }
        let fam = Self::classify_family(family_hint);
        if norm_key.is_empty()
            || norm_key == "calibri"
            || norm_key == "carlito"
            || norm_key == "arial"
        {
            self.slot_cache
                .insert((fam, is_bold_face, is_italic_face), Some(id));
        } else {
            self.slot_cache
                .entry((fam, is_bold_face, is_italic_face))
                .or_insert(Some(id));
        }
        match fam {
            LogicalFamily::Cjk => {
                if self.cjk_fallback.is_none() {
                    self.cjk_fallback = Some(id);
                }
            }
            LogicalFamily::Symbol => {
                if self.symbol_fallback.is_none() {
                    self.symbol_fallback = Some(id);
                }
            }
            _ => {
                if self.unicode_sym_fallback.is_none() {
                    self.unicode_sym_fallback = Some(id);
                }
            }
        }
        Some(id)
    }

    pub fn register_font_bytes(
        &mut self,
        family_hint: &str,
        face_index: usize,
        is_bold_face: bool,
        is_italic_face: bool,
        bytes: Vec<u8>,
    ) -> Option<u16> {
        let arc: Arc<[u8]> = Arc::from(bytes);
        self.register_font_arc(family_hint, face_index, is_bold_face, is_italic_face, arc)
    }

    fn lookup_or_query_named_face(&mut self, name: &str, bold: bool, italic: bool) -> Option<u16> {
        let key = normalize_family_key(name);
        if key.is_empty() {
            return None;
        }
        let exact = (bold as usize) | ((italic as usize) << 1);
        if let Some(slots) = self.named_faces.get(&key) {
            if let Some(id) = slots[exact] {
                return Some(id);
            }
        }
        if let Some(ref db) = self.shared_db {
            if let Some((arc_bytes, face_idx)) = db.query_font(name, bold, italic) {
                let db_clone = Arc::clone(&arc_bytes);
                if let Some(id) = self.register_font_arc(name, face_idx, bold, italic, db_clone) {
                    return Some(id);
                }
            }
        }
        let slots = self.named_faces.get(&key)?;
        if bold {
            if let Some(id) = slots[1] {
                return Some(id);
            }
        }
        if italic {
            if let Some(id) = slots[2] {
                return Some(id);
            }
        }
        slots[0].or(slots[1]).or(slots[2]).or(slots[3])
    }

    fn load_font_file(
        &mut self,
        path: &Path,
        face_index: usize,
        is_bold_face: bool,
        is_italic_face: bool,
    ) -> Option<u16> {
        if self.isolated {
            return None;
        }
        let path_str = path.to_string_lossy();
        let key = format!("{}#{}", path_str, face_index);
        if let Some(&id) = self.path_to_id.get(&key) {
            return Some(id);
        }
        if !path.is_file() {
            return None;
        }
        let arc: Arc<[u8]> = if let Some(existing) = self.raw_file_cache.get(path_str.as_ref()) {
            Arc::clone(existing)
        } else {
            let bytes = fs::read(path).ok()?;
            let a: Arc<[u8]> = Arc::from(bytes);
            self.raw_file_cache
                .insert(path_str.into_owned(), Arc::clone(&a));
            a
        };
        let parsed = SfntFont::parse(arc, face_index)?;
        if self.entries.len() >= 0xFFFE {
            return None;
        }
        let id = self.entries.len() as u16;
        let hint = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        self.entries.push(LoadedFontEntry {
            font: parsed,
            family_hint: hint,
            is_bold_face,
            is_italic_face,
            from_filesystem: true,
        });
        self.path_to_id.insert(key, id);
        Some(id)
    }

    fn try_load_filenames(&mut self, candidates: &[(&str, usize, bool, bool)]) -> Option<u16> {
        if self.isolated {
            return None;
        }
        let env_dirs = discover_env_font_dirs();
        let dirs = self.search_dirs.clone();
        // Candidate-first priority: check each requested filename across PPTX5_FONT_DIR
        // before falling back to system directories, and only move to fallback filenames
        // (such as Carlito for Arial) when no directory contains the higher-priority face.
        for &(file_name, idx, b, i) in candidates {
            for dir in &env_dirs {
                let full = dir.join(file_name);
                if let Some(id) = self.load_font_file(&full, idx, b, i) {
                    return Some(id);
                }
            }
            for dir in &dirs {
                if env_dirs.contains(dir) {
                    continue;
                }
                let full = dir.join(file_name);
                if let Some(id) = self.load_font_file(&full, idx, b, i) {
                    return Some(id);
                }
            }
        }
        None
    }

    fn classify_family(name: &str) -> LogicalFamily {
        let lower = name.trim().to_ascii_lowercase();
        if lower.contains("wingding") || lower.contains("webding") || lower == "symbol" {
            LogicalFamily::Symbol
        } else if lower.contains("malgun")
            || lower.contains("맑은")
            || lower.contains("gothic")
            || lower.contains("고딕")
            || lower.contains("gulim")
            || lower.contains("굴림")
            || lower.contains("dotum")
            || lower.contains("돋움")
            || lower.contains("batang")
            || lower.contains("바탕")
            || lower.contains("nanum")
            || lower.contains("나눔")
            || lower.contains("noto sans cjk")
            || lower.contains("pingfang")
            || lower.contains("yahei")
            || lower.contains("meiryo")
        {
            LogicalFamily::Cjk
        } else if lower.contains("courier")
            || lower.contains("consolas")
            || lower.contains("mono")
            || lower.contains("menlo")
        {
            LogicalFamily::Mono
        } else if lower.contains("times")
            || lower.contains("georgia")
            || lower.contains("cambria")
            || lower.contains("garamond")
            || lower.contains("serif")
            || lower.contains("caladea")
        {
            LogicalFamily::Serif
        } else if lower.contains("arial")
            || lower.contains("helvetica")
            || lower.contains("liberation sans")
            || lower.contains("arimo")
            || lower.contains("nimbus sans")
            || lower.contains("verdana")
            || lower.contains("tahoma")
            || lower.contains("trebuchet")
            || lower.contains("dejavu sans")
            || lower == "sans-serif"
            || lower == "sans"
        {
            LogicalFamily::Sans
        } else {
            // Default OOXML presentation fallback (empty, Calibri, Carlito, Aptos,
            // condensed/humanist Office sans faces) uses metric-compatible Carlito.
            LogicalFamily::Calibri
        }
    }

    fn resolve_family_slot(&mut self, fam: LogicalFamily, bold: bool, italic: bool) -> Option<u16> {
        if let Some(&cached) = self.slot_cache.get(&(fam, bold, italic)) {
            return cached;
        }
        let id = match (fam, bold, italic) {
            (LogicalFamily::Calibri, false, false) => self.try_load_filenames(&[
                ("calibri.ttf", 0, false, false),
                ("Calibri.ttf", 0, false, false),
                ("Carlito-Regular.ttf", 0, false, false),
                ("Arial.ttf", 0, false, false),
                ("arial.ttf", 0, false, false),
                ("LiberationSans-Regular.ttf", 0, false, false),
            ]),
            (LogicalFamily::Calibri, true, false) => self.try_load_filenames(&[
                ("calibrib.ttf", 0, true, false),
                ("Calibri Bold.ttf", 0, true, false),
                ("Carlito-Bold.ttf", 0, true, false),
                ("Arial-Bold.ttf", 0, true, false),
                ("Arial Bold.ttf", 0, true, false),
                ("arialbd.ttf", 0, true, false),
                ("LiberationSans-Bold.ttf", 0, true, false),
            ]),
            (LogicalFamily::Calibri, false, true) => self.try_load_filenames(&[
                ("calibrii.ttf", 0, false, true),
                ("Calibri Italic.ttf", 0, false, true),
                ("Carlito-Italic.ttf", 0, false, true),
                ("Arial Italic.ttf", 0, false, true),
                ("ariali.ttf", 0, false, true),
                ("LiberationSans-Italic.ttf", 0, false, true),
                ("Carlito-Regular.ttf", 0, false, false),
            ]),
            (LogicalFamily::Calibri, true, true) => self.try_load_filenames(&[
                ("calibriz.ttf", 0, true, true),
                ("Calibri Bold Italic.ttf", 0, true, true),
                ("Carlito-BoldItalic.ttf", 0, true, true),
                ("Arial Bold Italic.ttf", 0, true, true),
                ("arialbi.ttf", 0, true, true),
                ("LiberationSans-BoldItalic.ttf", 0, true, true),
                ("Carlito-Bold.ttf", 0, true, false),
            ]),
            (LogicalFamily::Sans, false, false) => self.try_load_filenames(&[
                ("Arial.ttf", 0, false, false),
                ("arial.ttf", 0, false, false),
                ("LiberationSans-Regular.ttf", 0, false, false),
                ("Carlito-Regular.ttf", 0, false, false),
                ("segoeui.ttf", 0, false, false),
                ("DejaVuSans.ttf", 0, false, false),
            ]),
            (LogicalFamily::Sans, true, false) => self.try_load_filenames(&[
                ("Arial-Bold.ttf", 0, true, false),
                ("Arial Bold.ttf", 0, true, false),
                ("arialbd.ttf", 0, true, false),
                ("LiberationSans-Bold.ttf", 0, true, false),
                ("Carlito-Bold.ttf", 0, true, false),
                ("segoeuib.ttf", 0, true, false),
                ("Arial.ttf", 0, false, false),
                ("Carlito-Regular.ttf", 0, false, false),
            ]),
            (LogicalFamily::Sans, false, true) => self.try_load_filenames(&[
                ("Arial Italic.ttf", 0, false, true),
                ("ariali.ttf", 0, false, true),
                ("LiberationSans-Italic.ttf", 0, false, true),
                ("Carlito-Italic.ttf", 0, false, true),
                ("Arial.ttf", 0, false, false),
                ("arial.ttf", 0, false, false),
                ("Carlito-Regular.ttf", 0, false, false),
            ]),
            (LogicalFamily::Sans, true, true) => self.try_load_filenames(&[
                ("Arial Bold Italic.ttf", 0, true, true),
                ("arialbi.ttf", 0, true, true),
                ("LiberationSans-BoldItalic.ttf", 0, true, true),
                ("Carlito-BoldItalic.ttf", 0, true, true),
                ("Arial-Bold.ttf", 0, true, false),
                ("arialbd.ttf", 0, true, false),
                ("Carlito-Bold.ttf", 0, true, false),
            ]),
            (LogicalFamily::Serif, false, false) => self.try_load_filenames(&[
                ("times.ttf", 0, false, false),
                ("Times New Roman.ttf", 0, false, false),
                ("LiberationSerif-Regular.ttf", 0, false, false),
                ("cambria.ttc", 0, false, false),
                ("Caladea-Regular.ttf", 0, false, false),
                ("Arial.ttf", 0, false, false),
            ]),
            (LogicalFamily::Serif, true, false) => self.try_load_filenames(&[
                ("timesbd.ttf", 0, true, false),
                ("Times New Roman Bold.ttf", 0, true, false),
                ("LiberationSerif-Bold.ttf", 0, true, false),
                ("cambriab.ttf", 0, true, false),
                ("Caladea-Bold.ttf", 0, true, false),
                ("Arial-Bold.ttf", 0, true, false),
            ]),
            (LogicalFamily::Serif, false, true) => self.try_load_filenames(&[
                ("timesi.ttf", 0, false, true),
                ("Times New Roman Italic.ttf", 0, false, true),
                ("LiberationSerif-Italic.ttf", 0, false, true),
                ("cambriai.ttf", 0, false, true),
                ("Caladea-Italic.ttf", 0, false, true),
            ]),
            (LogicalFamily::Serif, true, true) => self.try_load_filenames(&[
                ("timesbi.ttf", 0, true, true),
                ("Times New Roman Bold Italic.ttf", 0, true, true),
                ("LiberationSerif-BoldItalic.ttf", 0, true, true),
                ("cambriaz.ttf", 0, true, true),
                ("Caladea-BoldItalic.ttf", 0, true, true),
            ]),
            (LogicalFamily::Mono, b, i) => {
                let cands: &[(&str, usize, bool, bool)] = match (b, i) {
                    (false, false) => &[
                        ("cour.ttf", 0, false, false),
                        ("consola.ttf", 0, false, false),
                        ("Courier New.ttf", 0, false, false),
                        ("LiberationMono-Regular.ttf", 0, false, false),
                        ("DejaVuSansMono.ttf", 0, false, false),
                    ],
                    (true, false) => &[
                        ("courbd.ttf", 0, true, false),
                        ("consolab.ttf", 0, true, false),
                        ("Courier New Bold.ttf", 0, true, false),
                        ("LiberationMono-Bold.ttf", 0, true, false),
                    ],
                    (false, true) => &[
                        ("couri.ttf", 0, false, true),
                        ("consolai.ttf", 0, false, true),
                        ("Courier New Italic.ttf", 0, false, true),
                        ("LiberationMono-Italic.ttf", 0, false, true),
                    ],
                    (true, true) => &[
                        ("courbi.ttf", 0, true, true),
                        ("consolaz.ttf", 0, true, true),
                        ("Courier New Bold Italic.ttf", 0, true, true),
                        ("LiberationMono-BoldItalic.ttf", 0, true, true),
                    ],
                };
                self.try_load_filenames(cands)
            }
            (LogicalFamily::Symbol, _, _) => self.symbol_fallback.or(self.unicode_sym_fallback),
            (LogicalFamily::Cjk, true, _) => self
                .try_load_filenames(&[
                    ("NotoSansCJK-Bold.ttc", 1, true, false),
                    ("malgunbd.ttf", 0, true, false),
                    ("msyhbd.ttc", 0, true, false),
                    ("meiryob.ttc", 0, true, false),
                    ("AppleSDGothicNeo.ttc", 6, true, false),
                ])
                .or(self.cjk_fallback)
                .or(self.unicode_sym_fallback),
            (LogicalFamily::Cjk, false, _) => self.cjk_fallback.or(self.unicode_sym_fallback),
        };
        let id = id.or_else(|| self.try_query_shared_family_slot(fam, bold, italic));
        let resolved = id.or(self.unicode_sym_fallback).or(self.cjk_fallback);
        self.slot_cache.insert((fam, bold, italic), resolved);
        resolved
    }

    fn try_query_shared_family_slot(
        &mut self,
        fam: LogicalFamily,
        bold: bool,
        italic: bool,
    ) -> Option<u16> {
        self.shared_db.as_ref()?;
        let names: &[&str] = match fam {
            LogicalFamily::Calibri => &["Calibri", "Carlito", "Arial", "Liberation Sans"],
            LogicalFamily::Sans => &["Arial", "Carlito", "Liberation Sans", "DejaVu Sans"],
            LogicalFamily::Serif => &["Times New Roman", "Caladea", "Liberation Serif"],
            LogicalFamily::Mono => &["Courier New", "Consolas", "Liberation Mono"],
            LogicalFamily::Cjk => &[
                "Noto Sans CJK KR",
                "Malgun Gothic",
                "Apple SD Gothic Neo",
                "Noto Sans CJK",
            ],
            LogicalFamily::Symbol => &["Symbol", "Wingdings"],
        };
        for &family in names {
            if let Some(id) = self.lookup_or_query_named_face(family, bold, italic) {
                return Some(id);
            }
        }
        None
    }

    pub fn resolve_char(
        &mut self,
        ch: char,
        latin_family: &str,
        ea_family: Option<&str>,
        sym_family: Option<&str>,
        bold: bool,
        italic: bool,
    ) -> ResolvedGlyphMetrics {
        let cp = ch as u32;
        let prefer_cjk = is_wide_cjk(cp);
        let chosen_name = if (0xF020..=0xF0FF).contains(&cp) {
            sym_family.unwrap_or(latin_family)
        } else if prefer_cjk {
            ea_family.unwrap_or(latin_family)
        } else {
            latin_family
        };

        let named_exact = self.lookup_or_query_named_face(chosen_name, bold, italic);
        let primary_fam = if prefer_cjk {
            LogicalFamily::Cjk
        } else {
            Self::classify_family(chosen_name)
        };

        let mut try_ids: [Option<u16>; 5] = [None; 5];
        try_ids[0] = named_exact;
        try_ids[1] = self.resolve_family_slot(primary_fam, bold, italic);
        if prefer_cjk {
            try_ids[2] = self.cjk_fallback;
            try_ids[3] = self.unicode_sym_fallback;
        } else {
            try_ids[2] = self.unicode_sym_fallback;
            try_ids[3] = self.cjk_fallback;
            try_ids[4] = self.symbol_fallback;
        }

        for fid in try_ids.into_iter().flatten() {
            let entry = &self.entries[fid as usize];
            if self.isolated && entry.from_filesystem {
                continue;
            }
            let gid = entry.font.map_char(ch);
            if gid != 0 {
                let upem = entry.font.upem_f64();
                let (adv, _lsb) = entry.font.h_metrics(gid);
                let (asc, desc, gap) = if entry.font.win_ascent > 0 {
                    (
                        ((entry.font.win_ascent as f64) / upem).clamp(0.65, 1.25),
                        ((entry.font.win_descent as f64) / upem).clamp(0.15, 0.45),
                        0.0,
                    )
                } else {
                    (
                        ((entry.font.ascender as f64) / upem).clamp(0.65, 1.15),
                        (-(entry.font.descender as f64) / upem).clamp(0.15, 0.45),
                        ((entry.font.line_gap.max(0) as f64) / upem).clamp(0.0, 0.35),
                    )
                };
                let syn_bold = bold && !entry.is_bold_face;
                let syn_italic = italic && !entry.is_italic_face;
                let bold_extra = if syn_bold { 0.025 } else { 0.0 };
                return ResolvedGlyphMetrics {
                    cache_key: GlyphCacheKey::sfnt(fid, gid),
                    font_id: Some(fid),
                    glyph_id: gid,
                    advance_norm: (adv as f64) / upem + bold_extra,
                    ascender_norm: asc,
                    descender_norm: desc,
                    line_gap_norm: gap,
                    underline_pos_norm: -(entry.font.underline_pos as f64) / upem,
                    underline_thick_norm: ((entry.font.underline_thick as f64) / upem).max(0.045),
                    strike_pos_norm: -(entry.font.strikeout_pos as f64) / upem,
                    strike_thick_norm: ((entry.font.strikeout_thick as f64) / upem).max(0.045),
                    synthetic_bold: syn_bold,
                    synthetic_italic: syn_italic,
                };
            }
        }

        ResolvedGlyphMetrics {
            cache_key: GlyphCacheKey::fallback(ch),
            font_id: None,
            glyph_id: 0,
            advance_norm: fallback_advance_norm(ch),
            ascender_norm: 0.88,
            descender_norm: 0.22,
            line_gap_norm: 0.10,
            underline_pos_norm: 0.11,
            underline_thick_norm: 0.055,
            strike_pos_norm: -0.30,
            strike_thick_norm: 0.055,
            synthetic_bold: bold,
            synthetic_italic: italic,
        }
    }

    #[inline]
    pub fn kern_norm(&self, font_id: Option<u16>, left_gid: u16, right_gid: u16) -> f64 {
        if let Some(fid) = font_id {
            if let Some(entry) = self.entries.get(fid as usize) {
                let k = entry.font.kern_advance(left_gid, right_gid);
                if k != 0 {
                    return (k as f64) / entry.font.upem_f64();
                }
            }
        }
        0.0
    }

    pub fn compile_glyph_into_arena(
        &self,
        metrics: &ResolvedGlyphMetrics,
        ch: char,
        arena: &mut PathArena,
    ) -> ArenaPathRef {
        if let Some(fid) = metrics.font_id {
            if let Some(entry) = self.entries.get(fid as usize) {
                return entry.font.emit_glyph_normalized(metrics.glyph_id, arena);
            }
        }
        emit_fallback_glyph_normalized(ch, arena)
    }

    pub fn apply_vertical_gsub(&self, mut metrics: ResolvedGlyphMetrics) -> ResolvedGlyphMetrics {
        if let Some(fid) = metrics.font_id {
            if let Some(entry) = self.entries.get(fid as usize) {
                if let Some(sub_gid) = entry.font.gsub.substitute_vertical(metrics.glyph_id) {
                    if sub_gid != 0 && sub_gid < entry.font.num_glyphs {
                        let (adv, _) = entry.font.h_metrics(sub_gid);
                        let bold_extra = if metrics.synthetic_bold { 0.025 } else { 0.0 };
                        metrics.glyph_id = sub_gid;
                        metrics.cache_key = GlyphCacheKey::sfnt(fid, sub_gid);
                        metrics.advance_norm =
                            ((adv as f64) / entry.font.upem_f64() + bold_extra).clamp(0.05, 2.5);
                    }
                }
            }
        }
        metrics
    }

    pub fn apply_arabic_gsub(
        &self,
        mut metrics: ResolvedGlyphMetrics,
        form: ArabicJoinForm,
    ) -> ResolvedGlyphMetrics {
        if let Some(fid) = metrics.font_id {
            if let Some(entry) = self.entries.get(fid as usize) {
                if let Some(sub_gid) = entry.font.gsub.substitute_arabic(metrics.glyph_id, form) {
                    if sub_gid != 0 && sub_gid < entry.font.num_glyphs {
                        let (adv, _) = entry.font.h_metrics(sub_gid);
                        let bold_extra = if metrics.synthetic_bold { 0.025 } else { 0.0 };
                        metrics.glyph_id = sub_gid;
                        metrics.cache_key = GlyphCacheKey::sfnt(fid, sub_gid);
                        metrics.advance_norm =
                            ((adv as f64) / entry.font.upem_f64() + bold_extra).clamp(0.05, 2.5);
                    }
                }
            }
        }
        metrics
    }

    pub fn apply_indic_gsub(&self, mut metrics: ResolvedGlyphMetrics) -> ResolvedGlyphMetrics {
        if let Some(fid) = metrics.font_id {
            if let Some(entry) = self.entries.get(fid as usize) {
                if let Some(sub_gid) = entry.font.gsub.substitute_indic(metrics.glyph_id) {
                    if sub_gid != 0 && sub_gid < entry.font.num_glyphs {
                        let (adv, _) = entry.font.h_metrics(sub_gid);
                        let bold_extra = if metrics.synthetic_bold { 0.025 } else { 0.0 };
                        metrics.glyph_id = sub_gid;
                        metrics.cache_key = GlyphCacheKey::sfnt(fid, sub_gid);
                        metrics.advance_norm =
                            ((adv as f64) / entry.font.upem_f64() + bold_extra).clamp(0.05, 2.5);
                    }
                }
            }
        }
        metrics
    }

    pub fn apply_contextual_gsub(&self, font_id: u16, gids: &mut [u16]) -> usize {
        if let Some(entry) = self.entries.get(font_id as usize) {
            return entry.font.gsub.apply_contextual(gids);
        }
        0
    }

    pub fn substitute_ligature_gsub(&self, font_id: u16, gids: &[u16]) -> Option<(u16, usize)> {
        let entry = self.entries.get(font_id as usize)?;
        let (lig_gid, consumed) = entry.font.gsub.substitute_ligature(gids)?;
        if lig_gid != 0 && lig_gid < entry.font.num_glyphs && consumed >= 2 {
            Some((lig_gid, consumed))
        } else {
            None
        }
    }

    pub fn metrics_for_glyph_id(
        &self,
        font_id: u16,
        glyph_id: u16,
        mut base: ResolvedGlyphMetrics,
    ) -> ResolvedGlyphMetrics {
        if let Some(entry) = self.entries.get(font_id as usize) {
            if glyph_id != 0 && glyph_id < entry.font.num_glyphs {
                let (adv, _) = entry.font.h_metrics(glyph_id);
                let bold_extra = if base.synthetic_bold { 0.025 } else { 0.0 };
                base.glyph_id = glyph_id;
                base.cache_key = GlyphCacheKey::sfnt(font_id, glyph_id);
                base.advance_norm =
                    ((adv as f64) / entry.font.upem_f64() + bold_extra).clamp(0.05, 2.5);
            }
        }
        base
    }

    /// Queries GPOS mark-to-base (or mark-to-mark) attachment offset in EMU for `mark_gid`
    /// attached to `base_gid` in `font_id` at `font_size_emu`.
    pub fn query_mark_offset_emu(
        &self,
        font_id: Option<u16>,
        base_gid: u16,
        mark_gid: u16,
        is_mark_to_mark: bool,
        font_size_emu: f64,
    ) -> Option<(f64, f64)> {
        let fid = font_id?;
        let entry = self.entries.get(fid as usize)?;
        let (dx_f, dy_f) = if is_mark_to_mark {
            entry
                .font
                .mark_to_mark_offset(base_gid, mark_gid)
                .or_else(|| entry.font.mark_to_base_offset(base_gid, mark_gid))?
        } else {
            entry.font.mark_to_base_offset(base_gid, mark_gid)?
        };
        let scale = font_size_emu / entry.font.upem_f64();
        Some(((dx_f as f64) * scale, (dy_f as f64) * scale))
    }
}

#[cfg(test)]
mod font_priority_tests {
    use super::*;

    #[test]
    fn try_load_filenames_prefers_higher_priority_candidate_over_fallback_in_first_dir() {
        let bundled = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("workspace root")
            .join("assets")
            .join("fonts")
            .join("Carlito-Regular.ttf");
        let bold_bundled = bundled
            .parent()
            .expect("assets/fonts")
            .join("Carlito-Bold.ttf");
        let tmp = env::temp_dir().join(format!("pptx5_font_priority_test_{}", std::process::id()));
        let dir_a = tmp.join("a");
        let dir_b = tmp.join("b");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&dir_a).expect("mkdir a");
        fs::create_dir_all(&dir_b).expect("mkdir b");
        fs::copy(&bundled, dir_a.join("Carlito-Regular.ttf")).expect("copy fallback");
        fs::copy(&bold_bundled, dir_b.join("Arial.ttf")).expect("copy primary");

        let mut reg = FontRegistry {
            entries: Vec::new(),
            path_to_id: HashMap::new(),
            raw_file_cache: HashMap::new(),
            named_faces: HashMap::new(),
            slot_cache: HashMap::new(),
            search_dirs: vec![dir_a.clone(), dir_b.clone()],
            shared_db: None,
            symbol_fallback: None,
            unicode_sym_fallback: None,
            cjk_fallback: None,
            isolated: false,
        };
        let picked = reg
            .try_load_filenames(&[
                ("Arial.ttf", 0, false, false),
                ("Carlito-Regular.ttf", 0, false, false),
            ])
            .expect("should load Arial.ttf from dir_b");
        assert!(
            reg.path_to_id
                .iter()
                .any(|(k, &v)| v == picked && k.ends_with("Arial.ttf#0")),
            "expected Arial.ttf to take precedence over fallback Carlito-Regular.ttf in earlier dir, map={:?}",
            reg.path_to_id
        );
        let _ = fs::remove_dir_all(&tmp);
    }
}
