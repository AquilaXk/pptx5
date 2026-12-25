//! Hermetic 1.0-UPEM procedural vector glyph fallback for bullets, symbols,
//! emoji, circled numerals, math operators, and geometric glyphs when system
//! fonts lack outline tables (e.g. bitmap `sbix`/`CBDT` emoji fonts).

use pptx5_geom::{ArenaPathRef, PathArena, SubpathBuilder, SubpathFlags, SubpathShade};
use std::f64::consts::PI;

#[inline]
pub fn is_emoji_codepoint(cp: u32) -> bool {
    (0x1F300..=0x1FAFF).contains(&cp)
        || (0x2600..=0x27BF).contains(&cp)
        || (0x2300..=0x23FF).contains(&cp)
        || (0x2B00..=0x2BFF).contains(&cp)
}

#[inline]
pub fn fallback_advance_norm(ch: char) -> f64 {
    let cp = ch as u32;
    if ch == ' ' {
        0.28
    } else if ch == '\t' || is_wide_cjk(cp) || is_emoji_codepoint(cp) {
        1.0
    } else if matches!(
        ch,
        'i' | 'l' | '!' | '.' | ',' | ':' | ';' | '|' | '\'' | 'I'
    ) {
        0.30
    } else if matches!(ch, 'm' | 'w' | 'M' | 'W' | '@' | '%') {
        0.82
    } else {
        0.56
    }
}

#[inline]
pub fn is_wide_cjk(cp: u32) -> bool {
    (0x1100..=0x11FF).contains(&cp)
        || (0x2E80..=0x9FFF).contains(&cp)
        || (0xAC00..=0xD7AF).contains(&cp)
        || (0xF900..=0xFAFF).contains(&cp)
        || (0xFE30..=0xFE6F).contains(&cp)
        || (0xFF01..=0xFF60).contains(&cp)
        || (0x20000..=0x2FA1F).contains(&cp)
}

pub fn emit_fallback_glyph_normalized(ch: char, arena: &mut PathArena) -> ArenaPathRef {
    let sub_start = arena.mark_shape_start();
    if ch.is_whitespace() || matches!(ch, '\u{FE0E}' | '\u{FE0F}' | '\u{200D}') {
        return arena.finish_shape(sub_start);
    }
    let flags = SubpathFlags::fill_only(SubpathShade::Norm);
    let mut b = arena.begin_subpath(flags);

    match ch {
        // Bullets & geometric markers
        '\u{2022}' | '\u{25CF}' | '\u{00B7}' => {
            b.ellipse_loop(0.28, -0.32, 0.16, 0.16, true);
        }
        '\u{25CB}' | '\u{25E6}' => {
            b.ellipse_loop(0.28, -0.32, 0.17, 0.17, true);
            b.ellipse_loop(0.28, -0.32, 0.10, 0.10, false);
        }
        '\u{25AA}' | '\u{25A0}' => {
            b.rect_loop(0.11, -0.49, 0.34, 0.34, true);
        }
        '\u{25AB}' | '\u{25A1}' => {
            b.rect_loop(0.10, -0.50, 0.36, 0.36, true);
            b.rect_loop(0.17, -0.43, 0.22, 0.22, false);
        }
        '\u{25C6}' | '\u{2666}' => {
            b.move_to(0.28, -0.54)
                .line_to(0.48, -0.34)
                .line_to(0.28, -0.14)
                .line_to(0.08, -0.34)
                .close();
        }
        '\u{27A2}' | '\u{2794}' | '\u{2192}' | '\u{25B6}' => {
            b.move_to(0.08, -0.52)
                .line_to(0.50, -0.32)
                .line_to(0.08, -0.12)
                .line_to(0.20, -0.32)
                .close();
        }
        '\u{2190}' | '\u{25C0}' => {
            b.move_to(0.50, -0.52)
                .line_to(0.08, -0.32)
                .line_to(0.50, -0.12)
                .line_to(0.38, -0.32)
                .close();
        }
        '\u{2191}' | '\u{25B2}' => {
            b.move_to(0.29, -0.58)
                .line_to(0.50, -0.14)
                .line_to(0.29, -0.26)
                .line_to(0.08, -0.14)
                .close();
        }
        '\u{2193}' | '\u{25BC}' => {
            b.move_to(0.08, -0.54)
                .line_to(0.29, -0.42)
                .line_to(0.50, -0.54)
                .line_to(0.29, -0.10)
                .close();
        }
        '\u{2714}' | '\u{2713}' | '\u{2705}' => {
            b.move_to(0.10, -0.32)
                .line_to(0.32, -0.10)
                .line_to(0.84, -0.68)
                .line_to(0.74, -0.76)
                .line_to(0.31, -0.26)
                .line_to(0.19, -0.40)
                .close();
        }
        '\u{2718}' | '\u{2717}' | '\u{274C}' => {
            emit_bar(&mut b, 0.14, -0.66, 0.74, -0.08, 0.10);
            emit_bar(&mut b, 0.74, -0.66, 0.14, -0.08, 0.10);
        }
        '\u{2605}' | '\u{2B50}' | '\u{1F31F}' => {
            emit_star(&mut b, 0.48, -0.38, 0.36, 0.15, 5);
        }
        // Smiling & expressive face emoji (😀 😃 😄 😁 😆 😊 ☺ 🙂 😉 😎)
        '\u{1F600}'..='\u{1F60E}' | '\u{1F642}' | '\u{263A}' | '\u{263B}' => {
            emit_smiley_face(&mut b, true);
        }
        // Sad / neutral face emoji (😐 😑 🙁 ☹ 😢 😭)
        '\u{1F610}'..='\u{1F62D}' | '\u{1F641}' | '\u{2639}' => {
            emit_smiley_face(&mut b, false);
        }
        // Rocket emoji (🚀)
        '\u{1F680}' => {
            emit_rocket(&mut b);
        }
        // Heart emoji / symbols (❤ ♥ 💖 💙 💚 💛 💜)
        '\u{2764}' | '\u{2665}' | '\u{1F496}'..='\u{1F49C}' | '\u{1F9E1}' => {
            emit_heart(&mut b);
        }
        // Warning sign (⚠)
        '\u{26A0}' => {
            b.move_to(0.48, -0.76)
                .line_to(0.88, -0.06)
                .line_to(0.08, -0.06)
                .close();
            b.move_to(0.48, -0.60)
                .line_to(0.20, -0.14)
                .line_to(0.76, -0.14)
                .close();
            b.rect_loop(0.44, -0.48, 0.08, 0.18, true);
            b.ellipse_loop(0.48, -0.22, 0.045, 0.045, true);
        }
        // Lightning / Zap (⚡)
        '\u{26A1}' => {
            b.move_to(0.54, -0.78)
                .line_to(0.22, -0.34)
                .line_to(0.46, -0.34)
                .line_to(0.34, -0.02)
                .line_to(0.74, -0.44)
                .line_to(0.48, -0.44)
                .close();
        }
        // Fire / Flame (🔥)
        '\u{1F525}' => {
            b.move_to(0.48, -0.78)
                .line_to(0.68, -0.50)
                .line_to(0.74, -0.26)
                .line_to(0.62, -0.06)
                .line_to(0.34, -0.06)
                .line_to(0.22, -0.26)
                .line_to(0.30, -0.52)
                .close();
            b.ellipse_loop(0.48, -0.22, 0.11, 0.12, false);
        }
        // Globe (🌍 🌎 🌏 🌐)
        '\u{1F30D}'..='\u{1F310}' => {
            b.ellipse_loop(0.48, -0.38, 0.36, 0.36, true);
            b.ellipse_loop(0.48, -0.38, 0.29, 0.29, false);
            b.rect_loop(0.14, -0.41, 0.68, 0.06, true);
            b.rect_loop(0.45, -0.72, 0.06, 0.68, true);
        }
        // Sun (☀ ☼)
        '\u{2600}' | '\u{263C}' => {
            b.ellipse_loop(0.48, -0.38, 0.18, 0.18, true);
            for i in 0..8 {
                let a = (i as f64) * (PI / 4.0);
                let x0 = 0.48 + 0.24 * a.cos();
                let y0 = -0.38 + 0.24 * a.sin();
                let x1 = 0.48 + 0.37 * a.cos();
                let y1 = -0.38 + 0.37 * a.sin();
                emit_bar(&mut b, x0, y0, x1, y1, 0.055);
            }
        }
        // Padlock (🔒 🔓)
        '\u{1F512}' | '\u{1F513}' => {
            b.rect_loop(0.22, -0.40, 0.52, 0.36, true);
            b.ellipse_loop(0.48, -0.46, 0.18, 0.20, true);
            b.ellipse_loop(0.48, -0.46, 0.11, 0.13, false);
            b.ellipse_loop(0.48, -0.22, 0.06, 0.06, false);
        }
        // Thumbs up (👍)
        '\u{1F44D}' => {
            b.rect_loop(0.14, -0.42, 0.16, 0.34, true);
            b.move_to(0.34, -0.42)
                .line_to(0.48, -0.72)
                .line_to(0.58, -0.68)
                .line_to(0.54, -0.44)
                .line_to(0.80, -0.44)
                .line_to(0.76, -0.08)
                .line_to(0.34, -0.08)
                .close();
        }
        // Punctuation & dashes
        '-' | '\u{2010}' | '\u{2012}' | '\u{2013}' | '\u{2014}' => {
            b.rect_loop(0.08, -0.34, 0.36, 0.08, true);
        }
        '.' => {
            b.rect_loop(0.10, -0.12, 0.11, 0.12, true);
        }
        ',' => {
            b.move_to(0.11, -0.12)
                .line_to(0.22, -0.12)
                .line_to(0.16, 0.08)
                .line_to(0.08, 0.08)
                .close();
        }
        ':' => {
            b.rect_loop(0.10, -0.46, 0.11, 0.11, true);
            b.rect_loop(0.10, -0.12, 0.11, 0.12, true);
        }
        c if ('\u{2460}'..='\u{2473}').contains(&c) => {
            b.ellipse_loop(0.46, -0.36, 0.40, 0.40, true);
            b.ellipse_loop(0.46, -0.36, 0.32, 0.32, false);
            b.rect_loop(0.42, -0.56, 0.08, 0.40, true);
        }
        // Any other Unicode Emoji / Dingbat / Pictograph: clean rounded badge with 4-point sparkle (never a tofu box!)
        c if is_emoji_codepoint(c as u32) => {
            b.ellipse_loop(0.48, -0.38, 0.36, 0.36, true);
            b.ellipse_loop(0.48, -0.38, 0.29, 0.29, false);
            emit_star(&mut b, 0.48, -0.38, 0.21, 0.08, 4);
        }
        _ => {
            // Subtle centered dot-diamond replacement for rare unmapped symbols (avoids ugly tofu boxes)
            b.move_to(0.28, -0.54)
                .line_to(0.46, -0.34)
                .line_to(0.28, -0.14)
                .line_to(0.10, -0.34)
                .close();
            b.ellipse_loop(0.28, -0.34, 0.07, 0.07, false);
        }
    }

    b.finish();
    arena.finish_shape(sub_start)
}

fn emit_smiley_face(b: &mut SubpathBuilder<'_>, happy: bool) {
    // Outer ring
    b.ellipse_loop(0.48, -0.38, 0.38, 0.38, true);
    b.ellipse_loop(0.48, -0.38, 0.31, 0.31, false);
    // Eyes
    b.ellipse_loop(0.35, -0.47, 0.055, 0.065, true);
    b.ellipse_loop(0.61, -0.47, 0.055, 0.065, true);
    // Mouth arc (polygonal ribbon)
    let segs = 10usize;
    let r_out = 0.20;
    let r_in = 0.145;
    let cy = if happy { -0.37 } else { -0.14 };
    let (a_start, a_end) = if happy {
        (0.18 * PI, 0.82 * PI)
    } else {
        (1.18 * PI, 1.82 * PI)
    };
    for i in 0..=segs {
        let t = (i as f64) / (segs as f64);
        let a = a_start + (a_end - a_start) * t;
        let px = 0.48 + r_out * a.cos();
        let py = cy + r_out * a.sin();
        if i == 0 {
            b.move_to(px, py);
        } else {
            b.line_to(px, py);
        }
    }
    for i in (0..=segs).rev() {
        let t = (i as f64) / (segs as f64);
        let a = a_start + (a_end - a_start) * t;
        let px = 0.48 + r_in * a.cos();
        let py = cy + r_in * a.sin();
        b.line_to(px, py);
    }
    b.close();
}

fn emit_rocket(b: &mut SubpathBuilder<'_>) {
    // Angled 45-degree rocket body + nosecone
    b.move_to(0.82, -0.76)
        .line_to(0.74, -0.48)
        .line_to(0.48, -0.22)
        .line_to(0.28, -0.42)
        .line_to(0.54, -0.68)
        .close();
    // Porthole window cutout
    b.ellipse_loop(0.58, -0.50, 0.075, 0.075, false);
    // Left & bottom fins
    b.move_to(0.38, -0.56)
        .line_to(0.18, -0.54)
        .line_to(0.28, -0.40)
        .close();
    b.move_to(0.60, -0.34)
        .line_to(0.58, -0.14)
        .line_to(0.44, -0.24)
        .close();
    // Exhaust flame
    b.move_to(0.32, -0.34)
        .line_to(0.12, -0.06)
        .line_to(0.40, -0.24)
        .close();
}

fn emit_heart(b: &mut SubpathBuilder<'_>) {
    b.move_to(0.48, -0.10)
        .line_to(0.14, -0.44)
        .line_to(0.14, -0.62)
        .line_to(0.28, -0.74)
        .line_to(0.42, -0.72)
        .line_to(0.48, -0.62)
        .line_to(0.54, -0.72)
        .line_to(0.68, -0.74)
        .line_to(0.82, -0.62)
        .line_to(0.82, -0.44)
        .close();
}

fn emit_star(b: &mut SubpathBuilder<'_>, cx: f64, cy: f64, r_out: f64, r_in: f64, points: usize) {
    let total = points * 2;
    for i in 0..total {
        let ang = -PI * 0.5 + (i as f64) * (PI / (points as f64));
        let r = if i % 2 == 0 { r_out } else { r_in };
        let px = cx + r * ang.cos();
        let py = cy + r * ang.sin();
        if i == 0 {
            b.move_to(px, py);
        } else {
            b.line_to(px, py);
        }
    }
    b.close();
}

fn emit_bar(b: &mut SubpathBuilder<'_>, x0: f64, y0: f64, x1: f64, y1: f64, w: f64) {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let len = dx.hypot(dy).max(1e-6);
    let nx = (-dy / len) * (w * 0.5);
    let ny = (dx / len) * (w * 0.5);
    b.move_to(x0 + nx, y0 + ny)
        .line_to(x1 + nx, y1 + ny)
        .line_to(x1 - nx, y1 - ny)
        .line_to(x0 - nx, y0 - ny)
        .close();
}
