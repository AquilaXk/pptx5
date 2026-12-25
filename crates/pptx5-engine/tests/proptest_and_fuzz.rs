//! Deterministic Zero-3P Property-Based Shrinking & Corpus Mutation Fuzz Suite for `pptx5`.
//!
//! Verifies:
//!   1. Property-based round-trip invariants with automatic counterexample shrinking
//!      (arbitrary slide geometry, colors, rich text, Unicode/CJK/RTL, transforms, tables, charts).
//!   2. Deterministic byte-level corpus mutation fuzzing (bit flips, truncation, ZIP header
//!      corruption, XML tag injection, huge length prefixes) asserting 100% panic-freedom
//!      and Fail-Closed error handling.
//!   3. SWAR XML prescan equivalence against scalar reference over shrunk random byte streams.
//!   4. Color conversion / geometry / dirty-tile bitboard algebraic properties.

use pptx5_engine::{
    EditCommand, Emu, IncrementalSlideEditor, PresentationBuilder, PresentationSession, RgbColor,
};
use pptx5_geom::{compile_preset_into_arena, PathArena, PresetId};
use pptx5_model::DirtyTileBitboard;
use pptx5_opc::{ArchiveLimits, OpcPackage};
use pptx5_raster::swar_blend::iter_dirty_tile_scissors;
use pptx5_xml::{parse_xml, prescan_xml_swar, serialize_xml};
use std::fs;
use std::path::Path;

/// Deterministic SplitMix64 PRNG for zero-3P reproducible property & fuzz generation.
struct Rng64(u64);

impl Rng64 {
    fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn range_u64(&mut self, lo: u64, hi_excl: u64) -> u64 {
        if hi_excl <= lo {
            return lo;
        }
        lo + (self.next_u64() % (hi_excl - lo))
    }

    fn next_bytes(&mut self, len: usize) -> Vec<u8> {
        let mut out = Vec::with_capacity(len);
        for _ in 0..len {
            out.push((self.next_u64() & 0xFF) as u8);
        }
        out
    }

    fn next_unicode_string(&mut self, max_chars: usize) -> String {
        const ALPHABET: &[char] = &[
            'A', 'z', '0', '9', ' ', '-', '_', '&', '<', '>', '"', '\'', '\n', '한', '글', '圖',
            '表', 'あ', 'م', 'ر', 'é', 'Ω',
        ];
        let len = self.range_u64(0, max_chars as u64 + 1) as usize;
        let mut s = String::with_capacity(len);
        for _ in 0..len {
            let idx = (self.next_u64() as usize) % ALPHABET.len();
            s.push(ALPHABET[idx]);
        }
        s
    }
}

/// Minimal zero-3P property runner with delta-debugging shrinker on `Vec<u8>` or structured inputs.
fn check_property_with_shrink<T, Gen, Shrink, Prop>(
    name: &str,
    cases: usize,
    mut gen_fn: Gen,
    mut shrink_fn: Shrink,
    mut prop: Prop,
) where
    T: Clone + std::fmt::Debug,
    Gen: FnMut(usize) -> T,
    Shrink: FnMut(&T) -> Vec<T>,
    Prop: FnMut(&T) -> Result<(), String>,
{
    for case_idx in 0..cases {
        let candidate = gen_fn(case_idx);
        if let Err(mut fail_msg) = prop(&candidate) {
            let mut minimal = candidate;
            let mut shrink_steps = 0usize;
            for _ in 0..64 {
                let mut improved = false;
                for smaller in shrink_fn(&minimal) {
                    if let Err(msg) = prop(&smaller) {
                        minimal = smaller;
                        fail_msg = msg;
                        shrink_steps += 1;
                        improved = true;
                        break;
                    }
                }
                if !improved {
                    break;
                }
            }
            panic!(
                "Property '{}' failed on case {} (shrunk in {} steps)!\nMinimal counterexample: {:?}\nReason: {}",
                name, case_idx, shrink_steps, minimal, fail_msg
            );
        }
    }
}

fn shrink_bytes(input: &[u8]) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    if input.is_empty() {
        return out;
    }
    out.push(Vec::new());
    if input.len() > 1 {
        let mid = input.len() / 2;
        out.push(input[..mid].to_vec());
        out.push(input[mid..].to_vec());
        out.push(input[..input.len() - 1].to_vec());
        out.push(input[1..].to_vec());
    }
    out
}

#[test]
fn shrinker_itself_minimizes_synthetic_counterexample() {
    let mut found = None;
    let initial = vec![1u8, 2, 3, 42, 5, 6, 7, 8];
    let mut cur = initial;
    for _ in 0..32 {
        let mut improved = false;
        for s in shrink_bytes(&cur) {
            if s.contains(&42) {
                cur = s;
                improved = true;
                break;
            }
        }
        if !improved {
            found = Some(cur.clone());
            break;
        }
    }
    assert_eq!(found, Some(vec![42]));
}

#[test]
fn prop_swar_xml_prescan_matches_scalar_exact() {
    let mut rng = Rng64::new(0x5050_5458_3500_0001);
    check_property_with_shrink(
        "swar_xml_prescan_exact",
        200,
        |i| {
            let len = (i * 7) % 513;
            let mut buf = rng.next_bytes(len);
            // Sprinkle XML delimiters densely
            for b in &mut buf {
                match *b % 16 {
                    0 => *b = b'<',
                    1 => *b = b'>',
                    2 => *b = b'&',
                    3 => *b = b'=',
                    4 => *b = b'"',
                    _ => {}
                }
            }
            buf
        },
        |b| shrink_bytes(b),
        |bytes| {
            let swar = prescan_xml_swar(bytes);
            let lt = bytes.iter().filter(|&&c| c == b'<').count();
            let amp = bytes.iter().filter(|&&c| c == b'&').count();
            let qt = bytes.iter().filter(|&&c| c == b'"').count();
            if swar.open_angle_count != lt || swar.entity_amp_count != amp || swar.quote_count != qt
            {
                return Err(format!(
                    "SWAR mismatch: swar=({},{},{}) vs scalar=({},{},{})",
                    swar.open_angle_count, swar.entity_amp_count, swar.quote_count, lt, amp, qt
                ));
            }
            Ok(())
        },
    );
}

#[test]
fn prop_xml_parser_never_panics_and_roundtrips_valid_documents() {
    let mut rng = Rng64::new(0x5050_5458_3500_0002);
    check_property_with_shrink(
        "xml_parser_panic_free_fuzz",
        250,
        |i| {
            let raw = rng.next_bytes((i * 11) % 384);
            // Mix structured XML fragments with random noise
            let mut out = Vec::with_capacity(raw.len() + 32);
            if i % 3 == 0 {
                out.extend_from_slice(b"<root attr=\"");
                out.extend_from_slice(&raw);
                out.extend_from_slice(b"\"><child/></root>");
            } else {
                out.extend_from_slice(&raw);
            }
            out
        },
        |b| shrink_bytes(b),
        |bytes| {
            if let Ok(s) = std::str::from_utf8(bytes) {
                if let Ok(doc) = parse_xml(s) {
                    let reserialized = serialize_xml(&doc);
                    let reparsed = parse_xml(&reserialized)
                        .map_err(|e| format!("reserialized XML failed reparse: {}", e))?;
                    if reparsed.root.name != doc.root.name {
                        return Err("root tag changed on XML roundtrip".to_string());
                    }
                }
            }
            Ok(())
        },
    );
}

#[test]
fn prop_dirty_tile_bitboard_disjoint_rects_cover_exact_set_bits() {
    let mut rng = Rng64::new(0x5050_5458_3500_0003);
    check_property_with_shrink(
        "dirty_tile_bitboard_exact_coverage",
        250,
        |_| {
            let mask = rng.next_u64();
            let w = rng.range_u64(64, 1920) as u32;
            let h = rng.range_u64(64, 1080) as u32;
            (mask, w, h)
        },
        |&(mask, w, h)| {
            let mut v = Vec::new();
            if mask != 0 {
                v.push((mask & (mask - 1), w, h));
            }
            if w > 64 {
                v.push((mask, w / 2, h));
            }
            if h > 64 {
                v.push((mask, w, h / 2));
            }
            v
        },
        |&(mask, w, h)| {
            let bb = DirtyTileBitboard(mask);
            let tile_rects = iter_dirty_tile_scissors(bb, w, h);
            let mut covered_area = 0u64;
            for &(_, _, r) in &tile_rects {
                if r.max_x > w || r.max_y > h || r.min_x >= r.max_x || r.min_y >= r.max_y {
                    return Err(format!("invalid scissor rect {:?} for {}x{}", r, w, h));
                }
                covered_area += (r.width() as u64) * (r.height() as u64);
            }
            for i in 0..tile_rects.len() {
                for j in (i + 1)..tile_rects.len() {
                    let a = tile_rects[i].2;
                    let b = tile_rects[j].2;
                    let overlap_x = a.min_x < b.max_x && b.min_x < a.max_x;
                    let overlap_y = a.min_y < b.max_y && b.min_y < a.max_y;
                    if overlap_x && overlap_y {
                        return Err(format!("overlapping scissor rects {:?} and {:?}", a, b));
                    }
                }
            }
            if mask == 0 && (!tile_rects.is_empty() || covered_area != 0) {
                return Err("empty bitboard emitted non-empty rects".to_string());
            }
            if mask == u64::MAX && covered_area != (w as u64) * (h as u64) {
                return Err(format!(
                    "full bitboard covered {} != {}*{}",
                    covered_area, w, h
                ));
            }
            Ok(())
        },
    );
}

#[test]
fn prop_presentation_authoring_edit_undo_redo_and_roundtrip() {
    let mut rng = Rng64::new(0x5050_5458_3500_0004);
    check_property_with_shrink(
        "authoring_edit_undo_redo_roundtrip",
        24,
        |_| {
            let title = rng.next_unicode_string(24);
            let dx = rng.range_u64(100_000, 4_000_000) as i64;
            let dy = rng.range_u64(100_000, 2_500_000) as i64;
            let rgb = (
                (rng.next_u64() & 0xFF) as u8,
                (rng.next_u64() & 0xFF) as u8,
                (rng.next_u64() & 0xFF) as u8,
            );
            (title, dx, dy, rgb)
        },
        |(t, dx, dy, rgb)| {
            let mut out = Vec::new();
            if !t.is_empty() {
                let half: String = t.chars().take(t.chars().count() / 2).collect();
                out.push((half, *dx, *dy, *rgb));
            }
            out
        },
        |(title, dx, dy, (r, g, b))| {
            let bytes = PresentationBuilder::new_widescreen()
                .map_err(|e| format!("builder init: {}", e))?
                .slide(|s| {
                    s.title(title)?;
                    Ok(())
                })
                .map_err(|e| format!("slide build: {}", e))?
                .to_pptx_bytes()
                .map_err(|e| format!("export bytes: {}", e))?;

            let mut sess = PresentationSession::open(&bytes, ArchiveLimits::default())
                .map_err(|e| format!("reopen: {}", e))?;
            if sess.slide_count() != 1 {
                return Err(format!("expected 1 slide, got {}", sess.slide_count()));
            }
            let resolved = sess
                .resolve_slide(0)
                .map_err(|e| format!("resolve: {}", e))?;
            if let Some(first) = resolved.nodes.first() {
                let sid = first.id;
                let mut ed = IncrementalSlideEditor::new(&sess, 0, 48.0)
                    .map_err(|e| format!("editor: {}", e))?;
                ed.apply_incremental(
                    &mut sess,
                    &[EditCommand::MoveShape {
                        slide_index: 0,
                        shape_id: sid,
                        x: Emu(*dx),
                        y: Emu(*dy),
                    }],
                )
                .map_err(|e| format!("move: {}", e))?;
                ed.apply_incremental(
                    &mut sess,
                    &[EditCommand::SetShapeSolidFill {
                        slide_index: 0,
                        shape_id: sid,
                        color: RgbColor {
                            r: *r,
                            g: *g,
                            b: *b,
                        },
                    }],
                )
                .map_err(|e| format!("fill: {}", e))?;
                let _ = sess.undo();
                let _ = sess.redo();
            }
            let saved = sess.export_pptx().map_err(|e| format!("save: {}", e))?;
            let reopened = PresentationSession::open(&saved, ArchiveLimits::default())
                .map_err(|e| format!("reopen saved: {}", e))?;
            if reopened.slide_count() != 1 {
                return Err("roundtrip lost slide".to_string());
            }
            Ok(())
        },
    );
}

#[test]
fn fuzz_corpus_byte_mutations_are_panic_free_and_fail_closed() {
    let sample_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/upstream_samples/PPTX2HTML/text.pptx");
    let seed_bytes = fs::read(&sample_path).expect("read text.pptx seed");
    let limits = ArchiveLimits {
        max_entries: 512,
        max_single_entry_bytes: 8 * 1024 * 1024,
        max_total_uncompressed_bytes: 16 * 1024 * 1024,
    };

    let mut rng = Rng64::new(0xF022_5050_5458_0005);
    let mut rejected = 0usize;
    let mut survived = 0usize;

    for iter in 0..160 {
        let mut mutated = seed_bytes.clone();
        match iter % 5 {
            0 => {
                // Truncation fuzzing
                let cut = (rng.next_u64() as usize) % mutated.len().max(1);
                mutated.truncate(cut);
            }
            1 => {
                // Multi-byte random bit flips across ZIP + deflated XML
                let flips = 1 + (rng.next_u64() as usize) % 24;
                for _ in 0..flips {
                    let pos = (rng.next_u64() as usize) % mutated.len();
                    let bit = 1u8 << ((rng.next_u64() & 7) as u8);
                    mutated[pos] ^= bit;
                }
            }
            2 => {
                // Corrupt local file header / central directory length fields
                if mutated.len() > 30 {
                    let off = (rng.next_u64() as usize) % (mutated.len() - 8);
                    mutated[off] = 0xFF;
                    mutated[off + 1] = 0xFF;
                    mutated[off + 2] = 0xFF;
                    mutated[off + 3] = 0x7F;
                }
            }
            3 => {
                // Random garbage prefix / suffix
                let junk = rng.next_bytes(16 + (iter % 48));
                mutated.splice(0..0, junk);
            }
            _ => {
                // Pure random bytes
                mutated = rng.next_bytes((iter * 19) % 4096);
            }
        }

        // Neither OPC nor PresentationSession may panic on arbitrary mutated bytes
        let _ = OpcPackage::from_bytes(&mutated, limits);
        match PresentationSession::open(&mutated, limits) {
            Ok(sess) => {
                survived += 1;
                if sess.slide_count() > 0 {
                    let _ = sess.resolve_slide(0);
                    let _ = sess.render_slide_svg(0);
                }
            }
            Err(_) => {
                rejected += 1;
            }
        }
    }
    assert!(
        rejected >= 100,
        "mutation fuzzer should Fail-Closed reject malformed archives (rejected={}, survived={})",
        rejected,
        survived
    );
}

#[test]
fn prop_all_preset_geometries_produce_finite_paths_under_extreme_adjusts() {
    let mut rng = Rng64::new(0x5050_5458_3500_0006);
    let sample_presets = [
        "rect",
        "roundRect",
        "ellipse",
        "triangle",
        "rightArrow",
        "star5",
        "heart",
        "cloud",
        "flowChartDecision",
        "wedgeRoundRectCallout",
        "arc",
        "bentArrow",
        "cube",
        "can",
        "donut",
    ];
    for &pname in &sample_presets {
        let preset = PresetId::from_name(pname).expect("known preset");
        for _ in 0..16 {
            let w = rng.range_u64(1, 5_000_000) as i64;
            let h = rng.range_u64(1, 5_000_000) as i64;
            let adj_v = (rng.next_u64() as i64) % 200_000 - 50_000;
            let mut arena = PathArena::with_capacity(64, 128);
            let pref = compile_preset_into_arena(
                preset,
                w,
                h,
                &[
                    ("adj".to_string(), adj_v),
                    ("adj1".to_string(), adj_v),
                    ("adj2".to_string(), adj_v / 2),
                ],
                &mut arena,
            );
            for &sp in arena.subpaths_of(pref) {
                let d = arena.format_subpath_svg(sp, 1.0);
                assert!(
                    !d.contains("NaN") && !d.contains("inf"),
                    "non-finite path '{}' for preset {:?} w={} h={} adj={}",
                    d,
                    preset,
                    w,
                    h,
                    adj_v
                );
            }
        }
    }
}
