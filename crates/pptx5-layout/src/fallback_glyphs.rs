//! Hermetic 1.0-UPEM procedural vector glyph fallback for bullets, symbols,
//! circled numerals, and geometric glyphs when system fonts lack a codepoint.

use pptx5_geom::{ArenaPathRef, PathArena, SubpathBuilder, SubpathFlags, SubpathShade};
use std::f64::consts::PI;

#[inline]
pub fn fallback_advance_norm(ch: char) -> f64 {
    let cp = ch as u32;
    if ch == ' ' {
        0.28
    } else if ch == '\t' || is_wide_cjk(cp) {
        1.0
    } else if matches!(ch, 'i' | 'l' | '!' | '.' | ',' | ':' | ';' | '|' | '\'' | 'I') {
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
    if ch.is_whitespace() {
        return arena.finish_shape(sub_start);
    }
    let flags = SubpathFlags::fill_only(SubpathShade::Norm);
    let mut b = arena.begin_subpath(flags);

    match ch {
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
        '\u{25C6}' => {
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
        '\u{2714}' | '\u{2713}' => {
            b.move_to(0.07, -0.30)
                .line_to(0.23, -0.12)
                .line_to(0.54, -0.56)
                .line_to(0.46, -0.62)
                .line_to(0.22, -0.26)
                .line_to(0.14, -0.37)
                .close();
        }
        '\u{2718}' | '\u{2717}' => {
            emit_bar(&mut b, 0.10, -0.54, 0.48, -0.14, 0.08);
            emit_bar(&mut b, 0.48, -0.54, 0.10, -0.14, 0.08);
        }
        '\u{2605}' => {
            let cx = 0.32;
            let cy = -0.34;
            let r_out = 0.24;
            let r_in = 0.10;
            for i in 0..10 {
                let ang = -PI * 0.5 + (i as f64) * (PI / 5.0);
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
        '-' | '\u{2010}' | '\u{2012}' => {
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
        _ => {
            let adv = fallback_advance_norm(ch);
            let w = (adv - 0.14).max(0.16);
            b.rect_loop(0.07, -0.68, w, 0.68, true);
            if w > 0.28 {
                b.rect_loop(0.15, -0.58, w - 0.16, 0.48, false);
            }
        }
    }

    b.finish();
    arena.finish_shape(sub_start)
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
