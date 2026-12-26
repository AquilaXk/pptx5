#![forbid(unsafe_code)]
//! Standard OOXML `.thmx` theme package reader, writer, and `PresentationSession` applier
//! (ECMA-376 DrawingML §20.1.6).
//!
//! Enforces strict Fail-Closed bounds on archive size, entry count, uncompressed XML bytes,
//! DTD/entity rejection, external relationships, and presence of all 12 required color slots.

use crate::{
    read_rels_map, EngineError, PartTransaction, PresentationSession, RgbColor, UndoEntry,
};
use pptx5_model::ThemePalette;
use pptx5_opc::{ExternalRelationshipPolicy, OpcError, OpcPackage, ZipSecurityPolicy};
use pptx5_xml::{parse_xml, serialize_xml, XmlElement};

/// Maximum accepted raw `.thmx` package size in bytes (2 MiB).
pub const MAX_THMX_BYTES: usize = 2 * 1024 * 1024;
/// Maximum accepted ZIP entry count inside a `.thmx` package.
pub const MAX_THMX_ENTRIES: usize = 64;
/// Maximum accepted uncompressed XML part size inside a `.thmx` package (1 MiB).
pub const MAX_THMX_XML_BYTES: usize = 1024 * 1024;

const REQUIRED_COLOR_SLOTS: [&str; 12] = [
    "dk1", "lt1", "dk2", "lt2", "accent1", "accent2", "accent3", "accent4", "accent5", "accent6",
    "hlink", "folHlink",
];

const THMX_PART_CANDIDATES: [&str; 4] = [
    "theme/theme/theme1.xml",
    "ppt/theme/theme1.xml",
    "word/theme/theme1.xml",
    "xl/theme/theme1.xml",
];

/// Parsed DrawingML theme extracted from an OOXML `.thmx` package.
#[non_exhaustive]
#[derive(Debug, Clone)]
pub struct ThemePackage {
    pub name: String,
    pub palette: ThemePalette,
    /// Ordered 12-slot color scheme: `[dk1, lt1, dk2, lt2, accent1..accent6, hlink, folHlink]`.
    pub colors_12: [RgbColor; 12],
    pub major_latin_font: String,
    pub minor_latin_font: String,
    pub major_ea_font: Option<String>,
    pub minor_ea_font: Option<String>,
    /// Canonicalized `<a:theme ...>` XML ready to install into a presentation's theme part.
    pub theme_xml: String,
}

fn thmx_security_policy() -> ZipSecurityPolicy {
    ZipSecurityPolicy {
        max_entries: MAX_THMX_ENTRIES,
        max_single_entry_bytes: MAX_THMX_XML_BYTES,
        max_total_uncompressed_bytes: MAX_THMX_XML_BYTES * 2,
        external_relationships: ExternalRelationshipPolicy::Reject,
        ..ZipSecurityPolicy::default()
    }
}

fn extract_slot_rgb(slot: &XmlElement) -> Option<RgbColor> {
    for child in slot.child_elements() {
        match child.local_name() {
            "srgbClr" => {
                let hex = child.attr("val")?;
                return parse_hex6(hex);
            }
            "sysClr" => {
                if let Some(last) = child.attr("lastClr") {
                    if let Some(c) = parse_hex6(last) {
                        return Some(c);
                    }
                }
                return match child.attr("val").unwrap_or("") {
                    "window" | "btnHighlight" | "highlightText" => Some(RgbColor::WHITE),
                    "windowText" | "btnText" | "captionText" => Some(RgbColor::BLACK),
                    _ => None,
                };
            }
            _ => {}
        }
    }
    None
}

fn parse_hex6(raw: &str) -> Option<RgbColor> {
    let s = raw.trim().trim_start_matches('#');
    if s.len() != 6 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let r = u8::from_str_radix(&s[0..2], 16).ok()?;
    let g = u8::from_str_radix(&s[2..4], 16).ok()?;
    let b = u8::from_str_radix(&s[4..6], 16).ok()?;
    Some(RgbColor { r, g, b })
}

fn locate_theme_part(pkg: &OpcPackage) -> Option<String> {
    let root_rels = read_rels_map(pkg, "");
    for (rel_type, target) in root_rels.values() {
        if rel_type.ends_with("/theme") && pkg.get_part(target).is_some() {
            return Some(target.clone());
        }
    }
    for cand in THMX_PART_CANDIDATES {
        if pkg.get_part(cand).is_some() {
            return Some(cand.to_string());
        }
    }
    pkg.part_names()
        .iter()
        .find(|name| {
            let lower = name.to_ascii_lowercase();
            lower.ends_with(".xml") && lower.contains("theme/theme")
        })
        .cloned()
}

/// Parses and validates an OOXML `.thmx` package with Fail-Closed size, entry, XML, and
/// 12-slot color-scheme checks.
pub fn read_thmx_bytes(bytes: &[u8]) -> Result<ThemePackage, EngineError> {
    if bytes.is_empty() {
        return Err(EngineError::MissingStructure("empty .thmx payload"));
    }
    if bytes.len() > MAX_THMX_BYTES {
        return Err(EngineError::Opc(OpcError::LimitExceeded(
            ".thmx package exceeds 2 MiB size limit",
        )));
    }
    let pkg = OpcPackage::from_bytes_with_policy(bytes, thmx_security_policy())?;
    let theme_path = locate_theme_part(&pkg).ok_or(EngineError::MissingStructure(
        ".thmx archive missing theme1.xml part",
    ))?;
    let raw_bytes = pkg
        .get_part(&theme_path)
        .ok_or(EngineError::MissingStructure("theme1.xml part unreadable"))?;
    if raw_bytes.len() > MAX_THMX_XML_BYTES {
        return Err(EngineError::Opc(OpcError::LimitExceeded(
            "theme1.xml exceeds 1 MiB limit",
        )));
    }
    let xml_str = std::str::from_utf8(&raw_bytes)
        .map_err(|_| EngineError::MissingStructure("theme1.xml is not valid UTF-8"))?;
    parse_theme_xml_package(xml_str)
}

/// Parses a raw `<a:theme>` DrawingML XML document into a validated [`ThemePackage`].
pub fn parse_theme_xml_package(xml_str: &str) -> Result<ThemePackage, EngineError> {
    let doc = parse_xml(xml_str)?;
    if doc.root.local_name() != "theme" {
        return Err(EngineError::MissingStructure(
            "theme XML root element must be <a:theme>",
        ));
    }
    let theme_el = doc
        .root
        .find_child("themeElements")
        .ok_or(EngineError::MissingStructure(
            "theme XML missing <a:themeElements>",
        ))?;
    let clr_scheme = theme_el
        .find_child("clrScheme")
        .ok_or(EngineError::MissingStructure(
            "theme XML missing <a:clrScheme>",
        ))?;

    let mut colors_12 = [RgbColor::BLACK; 12];
    for (idx, slot_name) in REQUIRED_COLOR_SLOTS.iter().enumerate() {
        let slot_el = clr_scheme
            .find_child(slot_name)
            .ok_or(EngineError::MissingStructure(
                "theme clrScheme missing required color slot",
            ))?;
        colors_12[idx] = extract_slot_rgb(slot_el).ok_or(EngineError::MissingStructure(
            "theme clrScheme slot has invalid or missing color value",
        ))?;
    }

    let palette = ThemePalette::from_theme_xml(&doc.root);
    let name = doc
        .root
        .attr("name")
        .or_else(|| clr_scheme.attr("name"))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Theme")
        .to_string();

    Ok(ThemePackage {
        name,
        major_latin_font: palette.major_font.clone(),
        minor_latin_font: palette.minor_font.clone(),
        major_ea_font: palette.major_ea_font.clone(),
        minor_ea_font: palette.minor_ea_font.clone(),
        palette,
        colors_12,
        theme_xml: serialize_xml(&doc),
    })
}

/// Packages a [`ThemePackage`] as a standards-compliant OOXML `.thmx` archive.
pub fn write_thmx_bytes(theme: &ThemePackage) -> Result<Vec<u8>, EngineError> {
    let mut pkg = OpcPackage::new_empty();
    let ct = concat!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n",
        "<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">",
        "<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>",
        "<Default Extension=\"xml\" ContentType=\"application/xml\"/>",
        "<Override PartName=\"/theme/theme/theme1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.theme+xml\"/>",
        "</Types>"
    );
    let rels = concat!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n",
        "<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">",
        "<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme\" Target=\"theme/theme/theme1.xml\"/>",
        "</Relationships>"
    );
    pkg.set_part("[Content_Types].xml", ct.as_bytes().to_vec());
    pkg.set_part("_rels/.rels", rels.as_bytes().to_vec());
    pkg.set_part(
        "theme/theme/theme1.xml",
        theme.theme_xml.as_bytes().to_vec(),
    );
    Ok(pkg.to_bytes()?)
}

impl PresentationSession {
    /// Parses a `.thmx` theme package and applies it to slide master `master_index` (undoable).
    pub fn apply_thmx_bytes(
        &mut self,
        master_index: usize,
        thmx_bytes: &[u8],
    ) -> Result<ThemePackage, EngineError> {
        let theme = read_thmx_bytes(thmx_bytes)?;
        self.apply_theme_package(master_index, &theme)?;
        Ok(theme)
    }

    /// Applies an already-parsed [`ThemePackage`] to slide master `master_index` (undoable).
    pub fn apply_theme_package(
        &mut self,
        master_index: usize,
        theme: &ThemePackage,
    ) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let masters = self.slide_masters();
        let target = masters
            .get(master_index)
            .ok_or(EngineError::MissingStructure("master_index out of bounds"))?;
        let theme_path = target
            .theme_part_path
            .clone()
            .unwrap_or_else(|| "ppt/theme/theme1.xml".to_string());

        let mut tx = PartTransaction::new();
        tx.write_part(
            &self.package,
            &theme_path,
            theme.theme_xml.as_bytes().to_vec(),
        );
        let committed = tx.finish(&mut self.package);
        self.slide_cache.borrow_mut().clear();
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }

    /// Exports slide master `master_index`'s theme as a standalone OOXML `.thmx` package.
    pub fn export_thmx_bytes(&self, master_index: usize) -> Result<Vec<u8>, EngineError> {
        let masters = self.slide_masters();
        let target = masters
            .get(master_index)
            .ok_or(EngineError::MissingStructure("master_index out of bounds"))?;
        let theme_path = target
            .theme_part_path
            .clone()
            .unwrap_or_else(|| "ppt/theme/theme1.xml".to_string());
        let xml = self.package.get_part_str(&theme_path)?;
        let theme = parse_theme_xml_package(&xml)?;
        write_thmx_bytes(&theme)
    }
}
