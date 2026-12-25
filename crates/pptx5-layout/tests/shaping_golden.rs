#![forbid(unsafe_code)]
//! Deterministic OpenType Shaping Golden Tests for `pptx5-layout`.
//!
//! Pins exact glyph IDs, positions, spans, and codepoints for:
//! - GSUB LookupType 5/6 (Contextual & Chaining Contextual Substitution Format 3),
//!   including short-slice boundary edge cases (`len < bt + in + la`) preventing underflow
//! - GSUB LookupType 4 (Ligature Substitution Format 1), span text preservation, and
//!   `TextVerticalMode::WordArtVert` ligature guard on bundled `Carlito-Regular.ttf`
//! - GPOS LookupType 4 (Mark-to-Base) and LookupType 6 (Mark-to-Mark) exact `(dx, dy)` offsets
//! - Arabic contextual joining (`isol`/`init`/`medi`/`fina`) and Lam-Alef ligatures
//! - Indic syllable/Reph/pre-base matra/split-matra reordering

use pptx5_geom::PathArena;
use pptx5_layout::{
    compile_shape_text_layout, has_arabic_joining_chars, has_indic_chars, is_combining_mark,
    shape_arabic_contextual_chars, shape_indic_syllables, ArabicJoinForm, FontRegistry, GsubEngine,
    KerningEngine, LayoutCseStats, TextStyleCascade,
};
use pptx5_model::{
    Emu, ParagraphModel, PropMask, RawShapeStyle, RgbColor, RunPropMask, RunStylePatch, ShapeFlags,
    TextBodyProps, TextRunModel, TextVerticalMode,
};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

fn push_u16(buf: &mut Vec<u8>, v: u16) {
    buf.extend_from_slice(&v.to_be_bytes());
}

fn push_i16(buf: &mut Vec<u8>, v: i16) {
    buf.extend_from_slice(&v.to_be_bytes());
}

fn write_u16_at(buf: &mut [u8], off: usize, v: u16) {
    buf[off..off + 2].copy_from_slice(&v.to_be_bytes());
}

/// Builds a synthetic GSUB table containing:
/// - Lookup 0: LookupType 1 SingleSubst Format 2 mapping `target_gid -> repl_gid`
/// - Lookup 1: LookupType 6 ChainingContextSubst Format 3 matching
///   backtrack `[bt_gid]`, input `[in_gid]`, lookahead `[la_gid]`, applying Lookup 0 at seq_idx 0
/// - Lookup 2: LookupType 5 ContextSubst Format 3 matching
///   input `[ctx_a, ctx_b]`, applying Lookup 0 at seq_idx 1
/// - Lookup 3: LookupType 4 LigatureSubst Format 1 mapping `[lig_a, lig_b] -> lig_out`
fn build_synthetic_gsub_contextual_and_ligature() -> Vec<u8> {
    let mut b = Vec::new();
    // GSUB header (10 bytes): major=1, minor=0, scriptList, featureList, lookupList
    push_u16(&mut b, 1);
    push_u16(&mut b, 0);
    let script_off_pos = b.len();
    push_u16(&mut b, 0);
    let feat_off_pos = b.len();
    push_u16(&mut b, 0);
    let lookup_off_pos = b.len();
    push_u16(&mut b, 0);

    // ScriptList (minimal empty, 2 bytes)
    let script_off = b.len() as u16;
    write_u16_at(&mut b, script_off_pos, script_off);
    push_u16(&mut b, 0);

    // FeatureList: 2 features (`calt` -> [1, 2], `liga` -> [3])
    let feat_off = b.len();
    write_u16_at(&mut b, feat_off_pos, feat_off as u16);
    push_u16(&mut b, 2); // featureCount
    b.extend_from_slice(b"calt");
    let calt_rel_pos = b.len();
    push_u16(&mut b, 0);
    b.extend_from_slice(b"liga");
    let liga_rel_pos = b.len();
    push_u16(&mut b, 0);

    let calt_off = b.len();
    write_u16_at(&mut b, calt_rel_pos, (calt_off - feat_off) as u16);
    push_u16(&mut b, 0); // featureParams
    push_u16(&mut b, 2); // lookupIndexCount
    push_u16(&mut b, 1); // Lookup 1 (Type 6)
    push_u16(&mut b, 2); // Lookup 2 (Type 5)

    let liga_off = b.len();
    write_u16_at(&mut b, liga_rel_pos, (liga_off - feat_off) as u16);
    push_u16(&mut b, 0);
    push_u16(&mut b, 1);
    push_u16(&mut b, 3); // Lookup 3 (Type 4)

    // LookupList: 4 lookups
    let lookup_list = b.len();
    write_u16_at(&mut b, lookup_off_pos, lookup_list as u16);
    push_u16(&mut b, 4);
    let l_rel_pos = [b.len(), b.len() + 2, b.len() + 4, b.len() + 6];
    for _ in 0..4 {
        push_u16(&mut b, 0);
    }

    // Helper: append Coverage Format 1 for a slice of glyphs
    let push_cov1 = |buf: &mut Vec<u8>, glyphs: &[u16]| -> usize {
        let off = buf.len();
        push_u16(buf, 1);
        push_u16(buf, glyphs.len() as u16);
        for &g in glyphs {
            push_u16(buf, g);
        }
        off
    };

    // Lookup 0: SingleSubst Format 2: 20 -> 200, 31 -> 310
    let l0 = b.len();
    write_u16_at(&mut b, l_rel_pos[0], (l0 - lookup_list) as u16);
    push_u16(&mut b, 1); // LookupType 1
    push_u16(&mut b, 0); // flag
    push_u16(&mut b, 1); // subTableCount
    push_u16(&mut b, 8); // subtable offset from l0
    let _s0 = b.len();
    push_u16(&mut b, 2); // Format 2
    push_u16(&mut b, 10); // cov offset from s0
    push_u16(&mut b, 2); // glyphCount
    push_u16(&mut b, 200);
    push_u16(&mut b, 310);
    let _ = push_cov1(&mut b, &[20, 31]);

    // Lookup 1: ChainingContextSubst (Type 6) Format 3:
    // backtrack=[10], input=[20], lookahead=[30] => seq_lookup(0, lookup 0)
    let l1 = b.len();
    write_u16_at(&mut b, l_rel_pos[1], (l1 - lookup_list) as u16);
    push_u16(&mut b, 6);
    push_u16(&mut b, 0);
    push_u16(&mut b, 1);
    push_u16(&mut b, 8);
    let s1 = b.len();
    push_u16(&mut b, 3); // Format 3
    push_u16(&mut b, 1); // backtrackGlyphCount
    let bt_cov_rel = b.len();
    push_u16(&mut b, 0);
    push_u16(&mut b, 1); // inputGlyphCount
    let in_cov_rel = b.len();
    push_u16(&mut b, 0);
    push_u16(&mut b, 1); // lookaheadGlyphCount
    let la_cov_rel = b.len();
    push_u16(&mut b, 0);
    push_u16(&mut b, 1); // seqLookupCount
    push_u16(&mut b, 0); // sequenceIndex
    push_u16(&mut b, 0); // lookupListIndex (Lookup 0)
    let c_bt = push_cov1(&mut b, &[10]);
    write_u16_at(&mut b, bt_cov_rel, (c_bt - s1) as u16);
    let c_in = push_cov1(&mut b, &[20]);
    write_u16_at(&mut b, in_cov_rel, (c_in - s1) as u16);
    let c_la = push_cov1(&mut b, &[30]);
    write_u16_at(&mut b, la_cov_rel, (c_la - s1) as u16);

    // Lookup 2: ContextSubst (Type 5) Format 3:
    // input=[30, 31] => seq_lookup(1, lookup 0) (31 -> 310)
    let l2 = b.len();
    write_u16_at(&mut b, l_rel_pos[2], (l2 - lookup_list) as u16);
    push_u16(&mut b, 5);
    push_u16(&mut b, 0);
    push_u16(&mut b, 1);
    push_u16(&mut b, 8);
    let s2 = b.len();
    push_u16(&mut b, 3); // Format 3
    push_u16(&mut b, 2); // glyphCount
    push_u16(&mut b, 1); // seqLookupCount
    let s2_c0_rel = b.len();
    push_u16(&mut b, 0);
    let s2_c1_rel = b.len();
    push_u16(&mut b, 0);
    push_u16(&mut b, 1); // sequenceIndex = 1
    push_u16(&mut b, 0); // lookupListIndex = 0
    let c_s2_0 = push_cov1(&mut b, &[30]);
    write_u16_at(&mut b, s2_c0_rel, (c_s2_0 - s2) as u16);
    let c_s2_1 = push_cov1(&mut b, &[31]);
    write_u16_at(&mut b, s2_c1_rel, (c_s2_1 - s2) as u16);

    // Lookup 3: LigatureSubst (Type 4) Format 1: [40, 41] -> 401, [40, 42, 43] -> 402
    let l3 = b.len();
    write_u16_at(&mut b, l_rel_pos[3], (l3 - lookup_list) as u16);
    push_u16(&mut b, 4);
    push_u16(&mut b, 0);
    push_u16(&mut b, 1);
    push_u16(&mut b, 8);
    let s3 = b.len();
    push_u16(&mut b, 1); // Format 1
    let s3_cov_rel = b.len();
    push_u16(&mut b, 0);
    push_u16(&mut b, 1); // ligatureSetCount
    let s3_set_rel = b.len();
    push_u16(&mut b, 0);
    let c_s3 = push_cov1(&mut b, &[40]);
    write_u16_at(&mut b, s3_cov_rel, (c_s3 - s3) as u16);
    let set_off = b.len();
    write_u16_at(&mut b, s3_set_rel, (set_off - s3) as u16);
    push_u16(&mut b, 2); // ligatureCount
    let lig0_rel = b.len();
    push_u16(&mut b, 0);
    let lig1_rel = b.len();
    push_u16(&mut b, 0);
    let lig0_off = b.len();
    write_u16_at(&mut b, lig0_rel, (lig0_off - set_off) as u16);
    push_u16(&mut b, 402); // ligatureGlyph
    push_u16(&mut b, 3); // componentCount
    push_u16(&mut b, 42);
    push_u16(&mut b, 43);
    let lig1_off = b.len();
    write_u16_at(&mut b, lig1_rel, (lig1_off - set_off) as u16);
    push_u16(&mut b, 401);
    push_u16(&mut b, 2);
    push_u16(&mut b, 41);

    b
}

/// Builds a synthetic GPOS table with LookupType 4 (MarkToBase) and LookupType 6 (MarkToMark).
/// - MarkToBase: base gid 50 anchor `(420, 680)`, mark gid 90 anchor `(120, 620)` => `(300, 60)`
/// - MarkToMark: prev mark gid 90 anchor `(120, 820)`, mark gid 91 anchor `(100, 700)` => `(20, 120)`
fn build_synthetic_gpos_marks() -> Vec<u8> {
    let mut b = Vec::new();
    push_u16(&mut b, 1);
    push_u16(&mut b, 0);
    let script_pos = b.len();
    push_u16(&mut b, 0);
    let feat_pos = b.len();
    push_u16(&mut b, 0);
    let lookup_pos = b.len();
    push_u16(&mut b, 0);

    let script_off = b.len() as u16;
    write_u16_at(&mut b, script_pos, script_off);
    push_u16(&mut b, 0);

    let feat_off = b.len();
    write_u16_at(&mut b, feat_pos, feat_off as u16);
    push_u16(&mut b, 2);
    b.extend_from_slice(b"mark");
    let mark_rel = b.len();
    push_u16(&mut b, 0);
    b.extend_from_slice(b"mkmk");
    let mkmk_rel = b.len();
    push_u16(&mut b, 0);

    let mf = b.len();
    write_u16_at(&mut b, mark_rel, (mf - feat_off) as u16);
    push_u16(&mut b, 0);
    push_u16(&mut b, 1);
    push_u16(&mut b, 0);

    let mkf = b.len();
    write_u16_at(&mut b, mkmk_rel, (mkf - feat_off) as u16);
    push_u16(&mut b, 0);
    push_u16(&mut b, 1);
    push_u16(&mut b, 1);

    let ll = b.len();
    write_u16_at(&mut b, lookup_pos, ll as u16);
    push_u16(&mut b, 2);
    let l0_rel = b.len();
    push_u16(&mut b, 0);
    let l1_rel = b.len();
    push_u16(&mut b, 0);

    let build_mark_lookup = |buf: &mut Vec<u8>,
                             l_type: u16,
                             mark_gid: u16,
                             base_gid: u16,
                             mark_xy: (i16, i16),
                             base_xy: (i16, i16)|
     -> usize {
        let lo = buf.len();
        push_u16(buf, l_type);
        push_u16(buf, 0);
        push_u16(buf, 1);
        push_u16(buf, 8);
        let sub = buf.len();
        push_u16(buf, 1); // Format 1
        let mc_rel = buf.len();
        push_u16(buf, 0);
        let bc_rel = buf.len();
        push_u16(buf, 0);
        push_u16(buf, 1); // markClassCount
        let ma_rel = buf.len();
        push_u16(buf, 0);
        let ba_rel = buf.len();
        push_u16(buf, 0);

        let mc = buf.len();
        write_u16_at(buf, mc_rel, (mc - sub) as u16);
        push_u16(buf, 1);
        push_u16(buf, 1);
        push_u16(buf, mark_gid);

        let bc = buf.len();
        write_u16_at(buf, bc_rel, (bc - sub) as u16);
        push_u16(buf, 1);
        push_u16(buf, 1);
        push_u16(buf, base_gid);

        let ma = buf.len();
        write_u16_at(buf, ma_rel, (ma - sub) as u16);
        push_u16(buf, 1); // markCount
        push_u16(buf, 0); // class 0
        push_u16(buf, 6); // anchor offset from ma
        push_u16(buf, 1); // Anchor Format 1
        push_i16(buf, mark_xy.0);
        push_i16(buf, mark_xy.1);

        let ba = buf.len();
        write_u16_at(buf, ba_rel, (ba - sub) as u16);
        push_u16(buf, 1); // baseCount
        push_u16(buf, 4); // anchor offset from ba
        push_u16(buf, 1); // Anchor Format 1
        push_i16(buf, base_xy.0);
        push_i16(buf, base_xy.1);
        lo
    };

    let l0 = build_mark_lookup(&mut b, 4, 90, 50, (120, 620), (420, 680));
    write_u16_at(&mut b, l0_rel, (l0 - ll) as u16);
    let l1 = build_mark_lookup(&mut b, 6, 91, 90, (100, 700), (120, 820));
    write_u16_at(&mut b, l1_rel, (l1 - ll) as u16);
    b
}

#[test]
fn golden_gsub_contextual_lookup5_lookup6_ligatures_and_short_slice_safety() {
    let raw = build_synthetic_gsub_contextual_and_ligature();
    let len = raw.len();
    let engine = GsubEngine::parse(Arc::from(raw), Some((0, len)));
    assert_eq!(engine.contextual_rule_count(), 2);

    // Chaining context (Type 6): [10, 20, 30] => [10, 200, 30]; Context (Type 5): [30, 31] => [30, 310]
    let mut seq = [10u16, 20, 30, 31];
    let applied = engine.apply_contextual(&mut seq);
    assert_eq!(applied, 2);
    assert_eq!(seq, [10, 200, 30, 310]);

    // Non-matching context leaves glyphs untouched
    let mut no_match = [99u16, 20, 30];
    assert_eq!(engine.apply_contextual(&mut no_match), 0);
    assert_eq!(no_match, [99, 20, 30]);

    // Short-slice boundary regression guard (must never underflow when gids.len() < bt + in + la)
    let mut empty: [u16; 0] = [];
    assert_eq!(engine.apply_contextual(&mut empty), 0);
    let mut one = [20u16];
    assert_eq!(engine.apply_contextual(&mut one), 0);
    assert_eq!(one, [20]);
    let mut two_no_match = [10u16, 20];
    assert_eq!(engine.apply_contextual(&mut two_no_match), 0);
    assert_eq!(two_no_match, [10, 20]);

    // Ligature LookupType 4 exact glyph + consumed count
    assert_eq!(engine.substitute_ligature(&[40, 41, 99]), Some((401, 2)));
    assert_eq!(engine.substitute_ligature(&[40, 42, 43]), Some((402, 3)));
    assert_eq!(engine.substitute_ligature(&[40]), None);
    assert_eq!(engine.substitute_ligature(&[]), None);
}

#[test]
fn golden_gpos_mark_to_base_and_mark_to_mark_exact_anchor_offsets() {
    let raw = build_synthetic_gpos_marks();
    let len = raw.len();
    let engine = KerningEngine::parse(Arc::from(raw), None, Some((0, len)));
    assert_eq!(engine.mark_subtable_count(), 2);
    assert_eq!(
        engine.query_mark_to_base_offset_funits(50, 90),
        Some((300, 60))
    );
    assert_eq!(engine.query_mark_to_base_offset_funits(51, 90), None);
    assert_eq!(
        engine.query_mark_to_mark_offset_funits(90, 91),
        Some((20, 120))
    );
    assert_eq!(engine.query_mark_to_mark_offset_funits(90, 92), None);
    assert!(is_combining_mark('\u{0301}'));
    assert!(is_combining_mark('\u{064E}'));
    assert!(!is_combining_mark('A'));
}

#[test]
fn golden_arabic_contextual_joining_and_lam_alef_ligatures() {
    // "سلام" (Seen + Lam + Alef + Meem) -> Seen(init) + Lam-Alef(fina ligature U+FEFC) + Meem(isol)
    let salam = "\u{0633}\u{0644}\u{0627}\u{0645}";
    assert!(has_arabic_joining_chars(salam));
    let shaped = shape_arabic_contextual_chars(salam);
    assert_eq!(
        shaped,
        vec![
            ('\u{FEB3}', Some(ArabicJoinForm::Initial)),
            ('\u{FEFC}', Some(ArabicJoinForm::Final)),
            ('\u{FEE1}', Some(ArabicJoinForm::Isolated)),
        ]
    );

    // Standalone Lam + Fatha + Alef with Hamza above -> Lam-Alef-Hamza(isol U+FEF7) + preserved Fatha
    let lam_fatha_alef = "\u{0644}\u{064E}\u{0623}";
    assert_eq!(
        shape_arabic_contextual_chars(lam_fatha_alef),
        vec![
            ('\u{FEF7}', Some(ArabicJoinForm::Isolated)),
            ('\u{064E}', None),
        ]
    );

    // "كتب" (Kaf + Teh + Beh) -> Init + Medi + Fina
    let kataba = "\u{0643}\u{062A}\u{0628}";
    assert_eq!(
        shape_arabic_contextual_chars(kataba),
        vec![
            ('\u{FEDB}', Some(ArabicJoinForm::Initial)),
            ('\u{FE98}', Some(ArabicJoinForm::Medial)),
            ('\u{FE90}', Some(ArabicJoinForm::Final)),
        ]
    );
}

#[test]
fn golden_indic_syllable_reph_pre_matra_and_split_matra_reordering() {
    // Devanagari "कि" (Ka + short-i matra U+093F) -> pre-base matra moves before consonant
    let ki = "\u{0915}\u{093F}";
    assert!(has_indic_chars(ki));
    assert_eq!(shape_indic_syllables(ki), vec!['\u{093F}', '\u{0915}']);

    // Devanagari "क्ति" (Ka + Halant + Ta + short-i) -> short-i moves ahead of entire conjunct
    let kti = "\u{0915}\u{094D}\u{0924}\u{093F}";
    assert_eq!(
        shape_indic_syllables(kti),
        vec!['\u{093F}', '\u{0915}', '\u{094D}', '\u{0924}']
    );

    // Devanagari "कर्म" (Ka, then Ra + Halant + Ma) -> Reph (Ra+Halant) repositions after Ma
    let karma = "\u{0915}\u{0930}\u{094D}\u{092E}";
    assert_eq!(
        shape_indic_syllables(karma),
        vec!['\u{0915}', '\u{092E}', '\u{0930}', '\u{094D}']
    );

    // Bengali "কো" (Ka + split matra o U+09CB) -> e (U+09C7) + Ka + aa (U+09BE)
    let ko_bn = "\u{0995}\u{09CB}";
    assert_eq!(
        shape_indic_syllables(ko_bn),
        vec!['\u{09C7}', '\u{0995}', '\u{09BE}']
    );
}

#[test]
fn golden_carlito_ligature_glyph_positions_spans_and_wordart_vert_guard() {
    let font_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
    let carlito =
        std::fs::read(font_dir.join("Carlito-Regular.ttf")).expect("read Carlito-Regular.ttf");

    let mut fonts = FontRegistry::new();
    fonts.register_font_bytes("Carlito", 0, false, false, carlito);

    let run_layout = |fonts: &mut FontRegistry, text: &str, vert: TextVerticalMode| {
        let mut arena = PathArena::with_capacity(128, 512);
        let mut cse = HashMap::new();
        let mut stats = LayoutCseStats::default();
        let mut r_patch = RunStylePatch {
            font_size_hundredths_pt: 2_000,
            latin_font: Some("Carlito".to_string()),
            ..Default::default()
        };
        r_patch.mask.set(RunPropMask::FONT_SIZE);
        r_patch.mask.set(RunPropMask::LATIN_FONT);
        let para = ParagraphModel {
            level: 0,
            p_style: Default::default(),
            end_rpr: None,
            runs: vec![TextRunModel {
                text: text.to_string(),
                is_line_break: false,
                field_type: None,
                style: r_patch,
                math_ast: None,
            }],
        };
        let bp = TextBodyProps {
            vert,
            l_ins: Emu(0),
            r_ins: Emu(0),
            t_ins: Emu(0),
            b_ins: Emu(0),
            wrap: false,
            ..Default::default()
        };
        let synth = RawShapeStyle {
            id: 1,
            name: "GoldenShape".to_string(),
            prop_mask: PropMask(PropMask::TEXT),
            flags: ShapeFlags::default(),
            placeholder: None,
            xfrm: None,
            geom: None,
            fill: None,
            stroke: None,
            shadow: None,
            extra_effects: Default::default(),
            style_font_color: Some(RgbColor::BLACK),
            style_font_family: Some("Carlito".to_string()),
            body_props: Some(bp),
            lst_style: None,
            paragraphs: Vec::new(),
        };
        let cascade = TextStyleCascade {
            default_text_style: None,
            master_tx_styles: None,
            master_placeholder: None,
            layout_placeholder: None,
            slide_shape: &synth,
            slide_rels: None,
            theme_minor_font: "Carlito",
            theme_major_font: "Carlito",
        };
        compile_shape_text_layout(
            1,
            (Emu(3_000_000), Emu(3_000_000)),
            bp,
            &[para],
            &cascade,
            fonts,
            &mut arena,
            &mut cse,
            &mut stats,
        )
    };

    // Horizontal "office" triggers Carlito `ffi` ligature (6 chars -> 4 glyphs) while preserving full span text
    let horz = run_layout(&mut fonts, "office", TextVerticalMode::Horz);
    assert_eq!(horz.svg_spans.len(), 1);
    assert_eq!(horz.svg_spans[0].text, "office");
    assert_eq!(
        horz.glyphs.len(),
        4,
        "Carlito horizontal 'office' must collapse 'ffi' into 1 ligature glyph (o + ffi + c + e = 4)"
    );
    // Monotonically increasing deterministic X positions
    let xs: Vec<i64> = horz
        .glyphs
        .iter()
        .map(|g| g.local_affine_emu.tx.round() as i64)
        .collect();
    assert!(
        xs.windows(2).all(|w| w[1] > w[0]),
        "glyph X positions must increase monotonically: {xs:?}"
    );
    assert_eq!(xs[0], 0);
    // Repeat layout must produce bit-identical deterministic positions
    let horz2 = run_layout(&mut fonts, "office", TextVerticalMode::Horz);
    let xs2: Vec<i64> = horz2
        .glyphs
        .iter()
        .map(|g| g.local_affine_emu.tx.round() as i64)
        .collect();
    assert_eq!(xs, xs2);

    // WordArtVert must suppress horizontal ligatures so each letter stacks vertically (6 glyphs)
    let wav = run_layout(&mut fonts, "office", TextVerticalMode::WordArtVert);
    assert_eq!(
        wav.glyphs.len(),
        6,
        "WordArtVert must suppress 'ffi' ligature and emit all 6 upright glyphs"
    );
    let ys: Vec<i64> = wav
        .glyphs
        .iter()
        .map(|g| g.local_affine_emu.ty.round() as i64)
        .collect();
    assert!(
        ys.windows(2).all(|w| w[1] > w[0]),
        "WordArtVert Y positions must increase monotonically: {ys:?}"
    );
}
