use pptx5_geom::PathArena;
use pptx5_layout::{
    compile_shape_text_layout, compute_visual_bidi_order, decode_embedded_font_bytes,
    deobfuscate_odttf_bytes, is_rtl_codepoint, mirror_rtl_bracket, paragraph_has_strong_rtl,
    sanitize_hyperlink_url, AutoNumberTracker, FontRegistry, LayoutCseStats, TextStyleCascade,
};
use pptx5_model::{parse_leaf_shape, BulletMode, Emu, ThemePalette};
use pptx5_xml::parse_xml;
use std::collections::{BTreeMap, HashMap};

#[test]
fn uax9_bidi_rtl_analysis_00_arabic_greeting() {
    let sample = "مرحبا بالعالم 0";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_01_hebrew_greeting() {
    let sample = "שלום עולם 1";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_02_mixed_arabic_digits() {
    let sample = "السعر 1250 ريال 2";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_03_pure_latin() {
    let sample = "Clean Room Rust Engine 3";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), false);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, false);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_04_korean_hangul() {
    let sample = "클린룸 파워포인트 엔진 4";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), false);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, false);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_05_arabic_parens() {
    let sample = "اختبار (A+B) ناجح 5";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_06_arabic_greeting() {
    let sample = "مرحبا بالعالم 6";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_07_hebrew_greeting() {
    let sample = "שלום עולם 7";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_08_mixed_arabic_digits() {
    let sample = "السعر 1250 ريال 8";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_09_pure_latin() {
    let sample = "Clean Room Rust Engine 9";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), false);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, false);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_10_korean_hangul() {
    let sample = "클린룸 파워포인트 엔진 10";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), false);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, false);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_11_arabic_parens() {
    let sample = "اختبار (A+B) ناجح 11";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_12_arabic_greeting() {
    let sample = "مرحبا بالعالم 12";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_13_hebrew_greeting() {
    let sample = "שלום עולם 13";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_14_mixed_arabic_digits() {
    let sample = "السعر 1250 ريال 14";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_15_pure_latin() {
    let sample = "Clean Room Rust Engine 15";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), false);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, false);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_16_korean_hangul() {
    let sample = "클린룸 파워포인트 엔진 16";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), false);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, false);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_17_arabic_parens() {
    let sample = "اختبار (A+B) ناجح 17";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_18_arabic_greeting() {
    let sample = "مرحبا بالعالم 18";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_19_hebrew_greeting() {
    let sample = "שלום עולם 19";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_20_mixed_arabic_digits() {
    let sample = "السعر 1250 ريال 20";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_21_pure_latin() {
    let sample = "Clean Room Rust Engine 21";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), false);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, false);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_22_korean_hangul() {
    let sample = "클린룸 파워포인트 엔진 22";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), false);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, false);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_23_arabic_parens() {
    let sample = "اختبار (A+B) ناجح 23";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_24_arabic_greeting() {
    let sample = "مرحبا بالعالم 24";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_25_hebrew_greeting() {
    let sample = "שלום עולם 25";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_26_mixed_arabic_digits() {
    let sample = "السعر 1250 ريال 26";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_27_pure_latin() {
    let sample = "Clean Room Rust Engine 27";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), false);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, false);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_28_korean_hangul() {
    let sample = "클린룸 파워포인트 엔진 28";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), false);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, false);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_29_arabic_parens() {
    let sample = "اختبار (A+B) ناجح 29";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_30_arabic_greeting() {
    let sample = "مرحبا بالعالم 30";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_31_hebrew_greeting() {
    let sample = "שלום עולם 31";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_32_mixed_arabic_digits() {
    let sample = "السعر 1250 ريال 32";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_33_pure_latin() {
    let sample = "Clean Room Rust Engine 33";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), false);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, false);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_34_korean_hangul() {
    let sample = "클린룸 파워포인트 엔진 34";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), false);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, false);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_35_arabic_parens() {
    let sample = "اختبار (A+B) ناجح 35";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_36_arabic_greeting() {
    let sample = "مرحبا بالعالم 36";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_37_hebrew_greeting() {
    let sample = "שלום עולם 37";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_38_mixed_arabic_digits() {
    let sample = "السعر 1250 ريال 38";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), true);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, true);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn uax9_bidi_rtl_analysis_39_pure_latin() {
    let sample = "Clean Room Rust Engine 39";
    assert_eq!(paragraph_has_strong_rtl(sample.chars()), false);
    let chars: Vec<char> = sample.chars().collect();
    let order = compute_visual_bidi_order(&chars, false);
    assert_eq!(order.len(), chars.len());
    let mut sorted: Vec<usize> = order.iter().map(|&(idx, _)| idx).collect();
    sorted.sort_unstable();
    let expected: Vec<usize> = (0..chars.len()).collect();
    assert_eq!(sorted, expected);
    assert_eq!(mirror_rtl_bracket('('), ')');
    assert_eq!(mirror_rtl_bracket('['), ']');
    assert!(is_rtl_codepoint('م') && !is_rtl_codepoint('A'));
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_00() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 0) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111213-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111213-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_01() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 1) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111214-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111214-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_02() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 2) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111215-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111215-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_03() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 3) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111216-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111216-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_04() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 4) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111217-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111217-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_05() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 5) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111218-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111218-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_06() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 6) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111219-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111219-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_07() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 7) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{1011121A-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{1011121A-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_08() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 8) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{1011121B-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{1011121B-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_09() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 9) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{1011121C-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{1011121C-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_10() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 10) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{1011121D-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{1011121D-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_11() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 11) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{1011121E-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{1011121E-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_12() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 12) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{1011121F-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{1011121F-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_13() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 13) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111220-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111220-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_14() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 14) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111221-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111221-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_15() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 15) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111222-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111222-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_16() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 16) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111223-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111223-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_17() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 17) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111224-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111224-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_18() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 18) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111225-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111225-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_19() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 19) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111226-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111226-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_20() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 20) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111227-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111227-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_21() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 21) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111228-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111228-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_22() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 22) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111229-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111229-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_23() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 23) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{1011122A-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{1011122A-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_24() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 24) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{1011122B-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{1011122B-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_25() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 25) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{1011122C-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{1011122C-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_26() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 26) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{1011122D-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{1011122D-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_27() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 27) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{1011122E-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{1011122E-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_28() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 28) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{1011122F-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{1011122F-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_29() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 29) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111230-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111230-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_30() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 30) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111231-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111231-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_31() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 31) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111232-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111232-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_32() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 32) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111233-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111233-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_33() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 33) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111234-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111234-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_34() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 34) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111235-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111235-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_35() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 35) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111236-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111236-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_36() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 36) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111237-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111237-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_37() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 37) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111238-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111238-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_38() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 38) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{10111239-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{10111239-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn odttf_guid_xor32_and_eot_mtx_safety_39() {
    let mut fake_sfnt = vec![0u8; 64];
    fake_sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    for k in 4..64 {
        fake_sfnt[k] = ((k * 7 + 39) & 0xFF) as u8;
    }
    let once = deobfuscate_odttf_bytes(&fake_sfnt, "ppt/fonts/{1011123A-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("first xor");
    assert_ne!(&once[0..16], &fake_sfnt[0..16]);
    assert_eq!(&once[32..64], &fake_sfnt[32..64]);
    let twice = deobfuscate_odttf_bytes(&once, "ppt/fonts/{1011123A-2425-3637-4849-5A5B5C5D5E5F}.odttf").expect("reversible xor");
    assert_eq!(twice, fake_sfnt);
    assert!(decode_embedded_font_bytes(&[0x01, 0x02, 0x03], "ppt/fonts/font1.fntdata").is_none());
}

#[test]
fn hyperlink_autonum_and_font_registry_00() {
    assert_eq!(sanitize_hyperlink_url("https://example.com/deck").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "arabicPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(0, &bm, true).unwrap();
    let s2 = tracker.next_prefix(0, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_01() {
    assert_eq!(sanitize_hyperlink_url("http://localhost:8080/slide").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "arabicParenR".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(1, &bm, true).unwrap();
    let s2 = tracker.next_prefix(1, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_02() {
    assert_eq!(sanitize_hyperlink_url("mailto:team@example.org").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "alphaLcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(2, &bm, true).unwrap();
    let s2 = tracker.next_prefix(2, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_03() {
    assert_eq!(sanitize_hyperlink_url("#slide-jump").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "alphaUcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(3, &bm, true).unwrap();
    let s2 = tracker.next_prefix(3, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_04() {
    assert_eq!(sanitize_hyperlink_url("javascript:alert(1)").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "romanLcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(4, &bm, true).unwrap();
    let s2 = tracker.next_prefix(4, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_05() {
    assert_eq!(sanitize_hyperlink_url("JAVASCRIPT:evil()").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "romanUcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(5, &bm, true).unwrap();
    let s2 = tracker.next_prefix(5, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_06() {
    assert_eq!(sanitize_hyperlink_url("data:text/html,script").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "arabicPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(6, &bm, true).unwrap();
    let s2 = tracker.next_prefix(6, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_07() {
    assert_eq!(sanitize_hyperlink_url("vbscript:msgbox").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "arabicParenR".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(7, &bm, true).unwrap();
    let s2 = tracker.next_prefix(7, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_08() {
    assert_eq!(sanitize_hyperlink_url("   ").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "alphaLcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(8, &bm, true).unwrap();
    let s2 = tracker.next_prefix(8, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_09() {
    assert_eq!(sanitize_hyperlink_url("https://rust-lang.org").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "alphaUcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(0, &bm, true).unwrap();
    let s2 = tracker.next_prefix(0, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_10() {
    assert_eq!(sanitize_hyperlink_url("https://example.com/deck").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "romanLcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(1, &bm, true).unwrap();
    let s2 = tracker.next_prefix(1, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_11() {
    assert_eq!(sanitize_hyperlink_url("http://localhost:8080/slide").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "romanUcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(2, &bm, true).unwrap();
    let s2 = tracker.next_prefix(2, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_12() {
    assert_eq!(sanitize_hyperlink_url("mailto:team@example.org").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "arabicPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(3, &bm, true).unwrap();
    let s2 = tracker.next_prefix(3, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_13() {
    assert_eq!(sanitize_hyperlink_url("#slide-jump").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "arabicParenR".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(4, &bm, true).unwrap();
    let s2 = tracker.next_prefix(4, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_14() {
    assert_eq!(sanitize_hyperlink_url("javascript:alert(1)").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "alphaLcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(5, &bm, true).unwrap();
    let s2 = tracker.next_prefix(5, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_15() {
    assert_eq!(sanitize_hyperlink_url("JAVASCRIPT:evil()").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "alphaUcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(6, &bm, true).unwrap();
    let s2 = tracker.next_prefix(6, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_16() {
    assert_eq!(sanitize_hyperlink_url("data:text/html,script").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "romanLcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(7, &bm, true).unwrap();
    let s2 = tracker.next_prefix(7, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_17() {
    assert_eq!(sanitize_hyperlink_url("vbscript:msgbox").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "romanUcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(8, &bm, true).unwrap();
    let s2 = tracker.next_prefix(8, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_18() {
    assert_eq!(sanitize_hyperlink_url("   ").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "arabicPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(0, &bm, true).unwrap();
    let s2 = tracker.next_prefix(0, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_19() {
    assert_eq!(sanitize_hyperlink_url("https://rust-lang.org").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "arabicParenR".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(1, &bm, true).unwrap();
    let s2 = tracker.next_prefix(1, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_20() {
    assert_eq!(sanitize_hyperlink_url("https://example.com/deck").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "alphaLcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(2, &bm, true).unwrap();
    let s2 = tracker.next_prefix(2, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_21() {
    assert_eq!(sanitize_hyperlink_url("http://localhost:8080/slide").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "alphaUcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(3, &bm, true).unwrap();
    let s2 = tracker.next_prefix(3, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_22() {
    assert_eq!(sanitize_hyperlink_url("mailto:team@example.org").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "romanLcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(4, &bm, true).unwrap();
    let s2 = tracker.next_prefix(4, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_23() {
    assert_eq!(sanitize_hyperlink_url("#slide-jump").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "romanUcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(5, &bm, true).unwrap();
    let s2 = tracker.next_prefix(5, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_24() {
    assert_eq!(sanitize_hyperlink_url("javascript:alert(1)").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "arabicPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(6, &bm, true).unwrap();
    let s2 = tracker.next_prefix(6, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_25() {
    assert_eq!(sanitize_hyperlink_url("JAVASCRIPT:evil()").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "arabicParenR".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(7, &bm, true).unwrap();
    let s2 = tracker.next_prefix(7, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_26() {
    assert_eq!(sanitize_hyperlink_url("data:text/html,script").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "alphaLcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(8, &bm, true).unwrap();
    let s2 = tracker.next_prefix(8, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_27() {
    assert_eq!(sanitize_hyperlink_url("vbscript:msgbox").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "alphaUcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(0, &bm, true).unwrap();
    let s2 = tracker.next_prefix(0, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_28() {
    assert_eq!(sanitize_hyperlink_url("   ").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "romanLcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(1, &bm, true).unwrap();
    let s2 = tracker.next_prefix(1, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_29() {
    assert_eq!(sanitize_hyperlink_url("https://rust-lang.org").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "romanUcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(2, &bm, true).unwrap();
    let s2 = tracker.next_prefix(2, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_30() {
    assert_eq!(sanitize_hyperlink_url("https://example.com/deck").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "arabicPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(3, &bm, true).unwrap();
    let s2 = tracker.next_prefix(3, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_31() {
    assert_eq!(sanitize_hyperlink_url("http://localhost:8080/slide").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "arabicParenR".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(4, &bm, true).unwrap();
    let s2 = tracker.next_prefix(4, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_32() {
    assert_eq!(sanitize_hyperlink_url("mailto:team@example.org").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "alphaLcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(5, &bm, true).unwrap();
    let s2 = tracker.next_prefix(5, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_33() {
    assert_eq!(sanitize_hyperlink_url("#slide-jump").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "alphaUcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(6, &bm, true).unwrap();
    let s2 = tracker.next_prefix(6, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_34() {
    assert_eq!(sanitize_hyperlink_url("javascript:alert(1)").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "romanLcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(7, &bm, true).unwrap();
    let s2 = tracker.next_prefix(7, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_35() {
    assert_eq!(sanitize_hyperlink_url("JAVASCRIPT:evil()").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "romanUcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(8, &bm, true).unwrap();
    let s2 = tracker.next_prefix(8, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_36() {
    assert_eq!(sanitize_hyperlink_url("data:text/html,script").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "arabicPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(0, &bm, true).unwrap();
    let s2 = tracker.next_prefix(0, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_37() {
    assert_eq!(sanitize_hyperlink_url("vbscript:msgbox").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "arabicParenR".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(1, &bm, true).unwrap();
    let s2 = tracker.next_prefix(1, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_38() {
    assert_eq!(sanitize_hyperlink_url("   ").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "alphaLcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(2, &bm, true).unwrap();
    let s2 = tracker.next_prefix(2, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_39() {
    assert_eq!(sanitize_hyperlink_url("https://rust-lang.org").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "alphaUcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(3, &bm, true).unwrap();
    let s2 = tracker.next_prefix(3, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_40() {
    assert_eq!(sanitize_hyperlink_url("https://example.com/deck").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "romanLcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(4, &bm, true).unwrap();
    let s2 = tracker.next_prefix(4, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_41() {
    assert_eq!(sanitize_hyperlink_url("http://localhost:8080/slide").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "romanUcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(5, &bm, true).unwrap();
    let s2 = tracker.next_prefix(5, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_42() {
    assert_eq!(sanitize_hyperlink_url("mailto:team@example.org").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "arabicPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(6, &bm, true).unwrap();
    let s2 = tracker.next_prefix(6, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_43() {
    assert_eq!(sanitize_hyperlink_url("#slide-jump").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "arabicParenR".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(7, &bm, true).unwrap();
    let s2 = tracker.next_prefix(7, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_44() {
    assert_eq!(sanitize_hyperlink_url("javascript:alert(1)").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "alphaLcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(8, &bm, true).unwrap();
    let s2 = tracker.next_prefix(8, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_45() {
    assert_eq!(sanitize_hyperlink_url("JAVASCRIPT:evil()").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "alphaUcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(0, &bm, true).unwrap();
    let s2 = tracker.next_prefix(0, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_46() {
    assert_eq!(sanitize_hyperlink_url("data:text/html,script").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "romanLcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(1, &bm, true).unwrap();
    let s2 = tracker.next_prefix(1, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_47() {
    assert_eq!(sanitize_hyperlink_url("vbscript:msgbox").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "romanUcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(2, &bm, true).unwrap();
    let s2 = tracker.next_prefix(2, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_48() {
    assert_eq!(sanitize_hyperlink_url("   ").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "arabicPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(3, &bm, true).unwrap();
    let s2 = tracker.next_prefix(3, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_49() {
    assert_eq!(sanitize_hyperlink_url("https://rust-lang.org").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "arabicParenR".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(4, &bm, true).unwrap();
    let s2 = tracker.next_prefix(4, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_50() {
    assert_eq!(sanitize_hyperlink_url("https://example.com/deck").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "alphaLcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(5, &bm, true).unwrap();
    let s2 = tracker.next_prefix(5, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_51() {
    assert_eq!(sanitize_hyperlink_url("http://localhost:8080/slide").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "alphaUcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(6, &bm, true).unwrap();
    let s2 = tracker.next_prefix(6, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_52() {
    assert_eq!(sanitize_hyperlink_url("mailto:team@example.org").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "romanLcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(7, &bm, true).unwrap();
    let s2 = tracker.next_prefix(7, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_53() {
    assert_eq!(sanitize_hyperlink_url("#slide-jump").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "romanUcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(8, &bm, true).unwrap();
    let s2 = tracker.next_prefix(8, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_54() {
    assert_eq!(sanitize_hyperlink_url("javascript:alert(1)").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "arabicPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(0, &bm, true).unwrap();
    let s2 = tracker.next_prefix(0, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_55() {
    assert_eq!(sanitize_hyperlink_url("JAVASCRIPT:evil()").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "arabicParenR".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(1, &bm, true).unwrap();
    let s2 = tracker.next_prefix(1, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_56() {
    assert_eq!(sanitize_hyperlink_url("data:text/html,script").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "alphaLcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(2, &bm, true).unwrap();
    let s2 = tracker.next_prefix(2, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_57() {
    assert_eq!(sanitize_hyperlink_url("vbscript:msgbox").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "alphaUcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(3, &bm, true).unwrap();
    let s2 = tracker.next_prefix(3, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_58() {
    assert_eq!(sanitize_hyperlink_url("   ").is_some(), false);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "romanLcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(4, &bm, true).unwrap();
    let s2 = tracker.next_prefix(4, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn hyperlink_autonum_and_font_registry_59() {
    assert_eq!(sanitize_hyperlink_url("https://rust-lang.org").is_some(), true);
    let mut tracker = AutoNumberTracker::new();
    let bm = BulletMode::AutoNum { scheme: "romanUcPeriod".to_string(), start_at: 1 };
    let s1 = tracker.next_prefix(5, &bm, true).unwrap();
    let s2 = tracker.next_prefix(5, &bm, true).unwrap();
    assert!(!s1.is_empty() && s1 != s2);
    let mut reg = FontRegistry::new();
    let met = reg.resolve_char('A', "Calibri", None, None, false, false);
    assert!(met.advance_norm > 0.0);
}

#[test]
fn text_layout_compile_matrix_000_l_horz_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="300" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="horz" numCol="1" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="l" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1400" b="1"/><a:t>Clean-Room Layout Engine Paragraph 0 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_001_ctr_horz_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="301" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="horz" numCol="2" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="ctr" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1600" b="1"/><a:t>Clean-Room Layout Engine Paragraph 1 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_002_r_horz_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="302" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="horz" numCol="3" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="r" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1800" b="1"/><a:t>Clean-Room Layout Engine Paragraph 2 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_003_just_horz_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="303" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="horz" numCol="1" rtlCol="1"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="just" rtl="1"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2000" b="1"/><a:t>مرحبا بالعالم RTL Layout</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_004_dist_horz_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="304" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="horz" numCol="2" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="dist" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2200" b="1"/><a:t>Clean-Room Layout Engine Paragraph 4 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_005_l_vert_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="305" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert" numCol="3" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="l" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2400" b="1"/><a:t>Clean-Room Layout Engine Paragraph 5 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_006_ctr_vert_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="306" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert" numCol="1" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="ctr" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1400" b="1"/><a:t>Clean-Room Layout Engine Paragraph 6 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_007_r_vert_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="307" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert" numCol="2" rtlCol="1"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="r" rtl="1"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1600" b="1"/><a:t>مرحبا بالعالم RTL Layout</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_008_just_vert_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="308" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert" numCol="3" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="just" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1800" b="1"/><a:t>Clean-Room Layout Engine Paragraph 8 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_009_dist_vert_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="309" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert" numCol="1" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="dist" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2000" b="1"/><a:t>Clean-Room Layout Engine Paragraph 9 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_010_l_vert270_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="310" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert270" numCol="2" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="l" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2200" b="1"/><a:t>Clean-Room Layout Engine Paragraph 10 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_011_ctr_vert270_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="311" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert270" numCol="3" rtlCol="1"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="ctr" rtl="1"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2400" b="1"/><a:t>مرحبا بالعالم RTL Layout</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_012_r_vert270_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="312" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert270" numCol="1" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="r" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1400" b="1"/><a:t>Clean-Room Layout Engine Paragraph 12 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_013_just_vert270_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="313" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert270" numCol="2" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="just" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1600" b="1"/><a:t>Clean-Room Layout Engine Paragraph 13 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_014_dist_vert270_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="314" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert270" numCol="3" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="dist" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1800" b="1"/><a:t>Clean-Room Layout Engine Paragraph 14 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_015_l_eaVert_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="315" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="eaVert" numCol="1" rtlCol="1"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="l" rtl="1"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2000" b="1"/><a:t>مرحبا بالعالم RTL Layout</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_016_ctr_eaVert_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="316" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="eaVert" numCol="2" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="ctr" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2200" b="1"/><a:t>Clean-Room Layout Engine Paragraph 16 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_017_r_eaVert_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="317" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="eaVert" numCol="3" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="r" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2400" b="1"/><a:t>Clean-Room Layout Engine Paragraph 17 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_018_just_eaVert_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="318" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="eaVert" numCol="1" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="just" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1400" b="1"/><a:t>Clean-Room Layout Engine Paragraph 18 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_019_dist_eaVert_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="319" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="eaVert" numCol="2" rtlCol="1"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="dist" rtl="1"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1600" b="1"/><a:t>مرحبا بالعالم RTL Layout</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_020_l_wordArtVert_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="320" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="wordArtVert" numCol="3" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="l" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1800" b="1"/><a:t>Clean-Room Layout Engine Paragraph 20 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_021_ctr_wordArtVert_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="321" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="wordArtVert" numCol="1" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="ctr" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2000" b="1"/><a:t>Clean-Room Layout Engine Paragraph 21 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_022_r_wordArtVert_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="322" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="wordArtVert" numCol="2" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="r" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2200" b="1"/><a:t>Clean-Room Layout Engine Paragraph 22 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_023_just_wordArtVert_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="323" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="wordArtVert" numCol="3" rtlCol="1"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="just" rtl="1"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2400" b="1"/><a:t>مرحبا بالعالم RTL Layout</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_024_dist_wordArtVert_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="324" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="wordArtVert" numCol="1" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="dist" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1400" b="1"/><a:t>Clean-Room Layout Engine Paragraph 24 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_025_l_horz_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="325" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="horz" numCol="2" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="l" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1600" b="1"/><a:t>Clean-Room Layout Engine Paragraph 25 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_026_ctr_horz_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="326" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="horz" numCol="3" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="ctr" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1800" b="1"/><a:t>Clean-Room Layout Engine Paragraph 26 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_027_r_horz_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="327" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="horz" numCol="1" rtlCol="1"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="r" rtl="1"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2000" b="1"/><a:t>مرحبا بالعالم RTL Layout</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_028_just_horz_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="328" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="horz" numCol="2" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="just" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2200" b="1"/><a:t>Clean-Room Layout Engine Paragraph 28 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_029_dist_horz_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="329" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="horz" numCol="3" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="dist" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2400" b="1"/><a:t>Clean-Room Layout Engine Paragraph 29 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_030_l_vert_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="330" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert" numCol="1" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="l" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1400" b="1"/><a:t>Clean-Room Layout Engine Paragraph 30 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_031_ctr_vert_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="331" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert" numCol="2" rtlCol="1"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="ctr" rtl="1"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1600" b="1"/><a:t>مرحبا بالعالم RTL Layout</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_032_r_vert_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="332" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert" numCol="3" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="r" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1800" b="1"/><a:t>Clean-Room Layout Engine Paragraph 32 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_033_just_vert_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="333" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert" numCol="1" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="just" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2000" b="1"/><a:t>Clean-Room Layout Engine Paragraph 33 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_034_dist_vert_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="334" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert" numCol="2" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="dist" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2200" b="1"/><a:t>Clean-Room Layout Engine Paragraph 34 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_035_l_vert270_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="335" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert270" numCol="3" rtlCol="1"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="l" rtl="1"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2400" b="1"/><a:t>مرحبا بالعالم RTL Layout</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_036_ctr_vert270_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="336" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert270" numCol="1" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="ctr" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1400" b="1"/><a:t>Clean-Room Layout Engine Paragraph 36 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_037_r_vert270_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="337" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert270" numCol="2" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="r" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1600" b="1"/><a:t>Clean-Room Layout Engine Paragraph 37 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_038_just_vert270_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="338" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert270" numCol="3" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="just" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1800" b="1"/><a:t>Clean-Room Layout Engine Paragraph 38 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_039_dist_vert270_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="339" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert270" numCol="1" rtlCol="1"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="dist" rtl="1"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2000" b="1"/><a:t>مرحبا بالعالم RTL Layout</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_040_l_eaVert_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="340" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="eaVert" numCol="2" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="l" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2200" b="1"/><a:t>Clean-Room Layout Engine Paragraph 40 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_041_ctr_eaVert_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="341" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="eaVert" numCol="3" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="ctr" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2400" b="1"/><a:t>Clean-Room Layout Engine Paragraph 41 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_042_r_eaVert_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="342" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="eaVert" numCol="1" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="r" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1400" b="1"/><a:t>Clean-Room Layout Engine Paragraph 42 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_043_just_eaVert_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="343" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="eaVert" numCol="2" rtlCol="1"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="just" rtl="1"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1600" b="1"/><a:t>مرحبا بالعالم RTL Layout</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_044_dist_eaVert_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="344" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="eaVert" numCol="3" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="dist" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1800" b="1"/><a:t>Clean-Room Layout Engine Paragraph 44 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_045_l_wordArtVert_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="345" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="wordArtVert" numCol="1" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="l" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2000" b="1"/><a:t>Clean-Room Layout Engine Paragraph 45 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_046_ctr_wordArtVert_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="346" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="wordArtVert" numCol="2" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="ctr" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2200" b="1"/><a:t>Clean-Room Layout Engine Paragraph 46 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_047_r_wordArtVert_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="347" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="wordArtVert" numCol="3" rtlCol="1"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="r" rtl="1"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2400" b="1"/><a:t>مرحبا بالعالم RTL Layout</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_048_just_wordArtVert_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="348" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="wordArtVert" numCol="1" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="just" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1400" b="1"/><a:t>Clean-Room Layout Engine Paragraph 48 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_049_dist_wordArtVert_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="349" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="wordArtVert" numCol="2" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="dist" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1600" b="1"/><a:t>Clean-Room Layout Engine Paragraph 49 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_050_l_horz_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="350" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="horz" numCol="3" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="l" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1800" b="1"/><a:t>Clean-Room Layout Engine Paragraph 50 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_051_ctr_horz_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="351" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="horz" numCol="1" rtlCol="1"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="ctr" rtl="1"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2000" b="1"/><a:t>مرحبا بالعالم RTL Layout</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_052_r_horz_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="352" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="horz" numCol="2" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="r" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2200" b="1"/><a:t>Clean-Room Layout Engine Paragraph 52 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_053_just_horz_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="353" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="horz" numCol="3" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="just" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2400" b="1"/><a:t>Clean-Room Layout Engine Paragraph 53 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_054_dist_horz_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="354" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="horz" numCol="1" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="dist" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1400" b="1"/><a:t>Clean-Room Layout Engine Paragraph 54 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_055_l_vert_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="355" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert" numCol="2" rtlCol="1"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="l" rtl="1"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1600" b="1"/><a:t>مرحبا بالعالم RTL Layout</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_056_ctr_vert_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="356" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert" numCol="3" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="ctr" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1800" b="1"/><a:t>Clean-Room Layout Engine Paragraph 56 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_057_r_vert_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="357" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert" numCol="1" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="r" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2000" b="1"/><a:t>Clean-Room Layout Engine Paragraph 57 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_058_just_vert_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="358" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert" numCol="2" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="just" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2200" b="1"/><a:t>Clean-Room Layout Engine Paragraph 58 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_059_dist_vert_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="359" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert" numCol="3" rtlCol="1"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="dist" rtl="1"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2400" b="1"/><a:t>مرحبا بالعالم RTL Layout</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_060_l_vert270_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="360" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert270" numCol="1" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="l" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1400" b="1"/><a:t>Clean-Room Layout Engine Paragraph 60 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_061_ctr_vert270_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="361" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert270" numCol="2" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="ctr" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1600" b="1"/><a:t>Clean-Room Layout Engine Paragraph 61 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_062_r_vert270_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="362" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert270" numCol="3" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="r" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1800" b="1"/><a:t>Clean-Room Layout Engine Paragraph 62 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_063_just_vert270_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="363" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert270" numCol="1" rtlCol="1"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="just" rtl="1"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2000" b="1"/><a:t>مرحبا بالعالم RTL Layout</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_064_dist_vert270_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="364" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert270" numCol="2" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="dist" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2200" b="1"/><a:t>Clean-Room Layout Engine Paragraph 64 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_065_l_eaVert_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="365" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="eaVert" numCol="3" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="l" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2400" b="1"/><a:t>Clean-Room Layout Engine Paragraph 65 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_066_ctr_eaVert_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="366" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="eaVert" numCol="1" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="ctr" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1400" b="1"/><a:t>Clean-Room Layout Engine Paragraph 66 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_067_r_eaVert_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="367" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="eaVert" numCol="2" rtlCol="1"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="r" rtl="1"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1600" b="1"/><a:t>مرحبا بالعالم RTL Layout</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_068_just_eaVert_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="368" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="eaVert" numCol="3" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="just" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1800" b="1"/><a:t>Clean-Room Layout Engine Paragraph 68 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_069_dist_eaVert_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="369" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="eaVert" numCol="1" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="dist" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2000" b="1"/><a:t>Clean-Room Layout Engine Paragraph 69 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_070_l_wordArtVert_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="370" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="wordArtVert" numCol="2" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="l" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2200" b="1"/><a:t>Clean-Room Layout Engine Paragraph 70 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_071_ctr_wordArtVert_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="371" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="wordArtVert" numCol="3" rtlCol="1"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="ctr" rtl="1"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2400" b="1"/><a:t>مرحبا بالعالم RTL Layout</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_072_r_wordArtVert_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="372" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="wordArtVert" numCol="1" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="r" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1400" b="1"/><a:t>Clean-Room Layout Engine Paragraph 72 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_073_just_wordArtVert_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="373" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="wordArtVert" numCol="2" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="just" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1600" b="1"/><a:t>Clean-Room Layout Engine Paragraph 73 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_074_dist_wordArtVert_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="374" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="wordArtVert" numCol="3" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="dist" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1800" b="1"/><a:t>Clean-Room Layout Engine Paragraph 74 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_075_l_horz_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="375" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="horz" numCol="1" rtlCol="1"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="l" rtl="1"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2000" b="1"/><a:t>مرحبا بالعالم RTL Layout</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_076_ctr_horz_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="376" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="horz" numCol="2" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="ctr" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2200" b="1"/><a:t>Clean-Room Layout Engine Paragraph 76 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_077_r_horz_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="377" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="horz" numCol="3" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="r" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2400" b="1"/><a:t>Clean-Room Layout Engine Paragraph 77 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_078_just_horz_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="378" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="horz" numCol="1" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="just" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1400" b="1"/><a:t>Clean-Room Layout Engine Paragraph 78 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_079_dist_horz_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="379" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="horz" numCol="2" rtlCol="1"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="dist" rtl="1"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1600" b="1"/><a:t>مرحبا بالعالم RTL Layout</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_080_l_vert_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="380" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert" numCol="3" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="l" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1800" b="1"/><a:t>Clean-Room Layout Engine Paragraph 80 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_081_ctr_vert_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="381" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert" numCol="1" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="ctr" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2000" b="1"/><a:t>Clean-Room Layout Engine Paragraph 81 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_082_r_vert_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="382" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert" numCol="2" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="r" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2200" b="1"/><a:t>Clean-Room Layout Engine Paragraph 82 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_083_just_vert_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="383" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert" numCol="3" rtlCol="1"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="just" rtl="1"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2400" b="1"/><a:t>مرحبا بالعالم RTL Layout</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_084_dist_vert_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="384" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert" numCol="1" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="dist" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1400" b="1"/><a:t>Clean-Room Layout Engine Paragraph 84 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_085_l_vert270_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="385" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert270" numCol="2" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="l" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1600" b="1"/><a:t>Clean-Room Layout Engine Paragraph 85 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_086_ctr_vert270_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="386" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert270" numCol="3" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="ctr" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1800" b="1"/><a:t>Clean-Room Layout Engine Paragraph 86 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_087_r_vert270_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="387" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert270" numCol="1" rtlCol="1"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="r" rtl="1"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2000" b="1"/><a:t>مرحبا بالعالم RTL Layout</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_088_just_vert270_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="388" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert270" numCol="2" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="just" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2200" b="1"/><a:t>Clean-Room Layout Engine Paragraph 88 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_089_dist_vert270_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="389" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="vert270" numCol="3" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="dist" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2400" b="1"/><a:t>Clean-Room Layout Engine Paragraph 89 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_090_l_eaVert_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="390" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="eaVert" numCol="1" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="l" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1400" b="1"/><a:t>Clean-Room Layout Engine Paragraph 90 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_091_ctr_eaVert_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="391" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="eaVert" numCol="2" rtlCol="1"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="ctr" rtl="1"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1600" b="1"/><a:t>مرحبا بالعالم RTL Layout</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_092_r_eaVert_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="392" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="eaVert" numCol="3" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="r" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1800" b="1"/><a:t>Clean-Room Layout Engine Paragraph 92 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_093_just_eaVert_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="393" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="eaVert" numCol="1" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="just" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2000" b="1"/><a:t>Clean-Room Layout Engine Paragraph 93 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_094_dist_eaVert_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="394" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="eaVert" numCol="2" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="dist" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2200" b="1"/><a:t>Clean-Room Layout Engine Paragraph 94 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_095_l_wordArtVert_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="395" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="wordArtVert" numCol="3" rtlCol="1"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="l" rtl="1"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2400" b="1"/><a:t>مرحبا بالعالم RTL Layout</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_096_ctr_wordArtVert_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="396" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="wordArtVert" numCol="1" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="ctr" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1400" b="1"/><a:t>Clean-Room Layout Engine Paragraph 96 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_097_r_wordArtVert_col2() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="397" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="wordArtVert" numCol="2" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="r" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1600" b="1"/><a:t>Clean-Room Layout Engine Paragraph 97 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_098_just_wordArtVert_col3() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="398" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="wordArtVert" numCol="3" rtlCol="0"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="just" rtl="0"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="1800" b="1"/><a:t>Clean-Room Layout Engine Paragraph 98 with Wrapping and Metrics</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}

#[test]
fn text_layout_compile_matrix_099_dist_wordArtVert_col1() {
    let theme = ThemePalette::default();
    let mut cmap = BTreeMap::new();
    cmap.insert("tx1".to_string(), "dk1".to_string());
    let xml = r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="399" name="T"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="3657600" cy="1828800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr vert="wordArtVert" numCol="1" rtlCol="1"><a:spAutoFit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="dist" rtl="1"><a:buChar char="•"/></a:pPr><a:r><a:rPr sz="2000" b="1"/><a:t>مرحبا بالعالم RTL Layout</a:t></a:r></a:p></p:txBody></p:sp>"#;
    let doc = parse_xml(xml).unwrap();
    let shape = parse_leaf_shape(&doc.root, &theme, &cmap).unwrap();
    let cascade = TextStyleCascade {
        default_text_style: None,
        master_tx_styles: None,
        master_placeholder: None,
        layout_placeholder: None,
        slide_shape: &shape,
        slide_rels: None,
        theme_minor_font: "Calibri",
        theme_major_font: "Calibri Light",
    };
    let mut fonts = FontRegistry::new();
    let mut arena = PathArena::with_capacity(64, 256);
    let mut gcse = HashMap::new();
    let mut stats = LayoutCseStats::default();
    let compiled = compile_shape_text_layout(
        1,
        (Emu(3_657_600), Emu(1_828_800)),
        shape.body_props.unwrap_or_default(),
        &shape.paragraphs,
        &cascade,
        &mut fonts,
        &mut arena,
        &mut gcse,
        &mut stats,
    );
    assert!(!compiled.glyphs.is_empty() || !compiled.svg_spans.is_empty());
}
