//! Bit-classified 128-entry ASCII LUT + UAX#14 CJK/Hangul + Latin line breaker,
//! Kinsoku punctuation guard, tab-stop grid solver, and 9-level auto-number tracker.

use crate::fallback_glyphs::is_wide_cjk;
use pptx5_model::{format_auto_number, BulletMode, Emu, TextAlign};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct BreakClassBits(pub u8);

impl BreakClassBits {
    pub const SPACE: u8 = 1 << 0;
    pub const TAB: u8 = 1 << 1;
    pub const HARD_BR: u8 = 1 << 2;
    pub const CJK_SYLLABLE: u8 = 1 << 3;
    pub const KINSOKU_NO_START: u8 = 1 << 4;
    pub const KINSOKU_NO_END: u8 = 1 << 5;
    pub const BREAK_AFTER_PUNCT: u8 = 1 << 6;
    pub const HANGUL_SYLLABLE: u8 = 1 << 7;

    #[inline(always)]
    pub const fn has(self, bit: u8) -> bool {
        (self.0 & bit) != 0
    }
}

const fn build_ascii_break_lut() -> [u8; 128] {
    let mut lut = [0u8; 128];
    lut[b'\t' as usize] = BreakClassBits::TAB;
    lut[b'\n' as usize] = BreakClassBits::HARD_BR;
    lut[b'\r' as usize] = BreakClassBits::HARD_BR;
    lut[b' ' as usize] = BreakClassBits::SPACE;
    lut[b'-' as usize] = BreakClassBits::BREAK_AFTER_PUNCT;
    lut[b'/' as usize] = BreakClassBits::BREAK_AFTER_PUNCT;
    lut[b'.' as usize] = BreakClassBits::KINSOKU_NO_START;
    lut[b',' as usize] = BreakClassBits::KINSOKU_NO_START;
    lut[b'!' as usize] = BreakClassBits::KINSOKU_NO_START;
    lut[b'?' as usize] = BreakClassBits::KINSOKU_NO_START;
    lut[b':' as usize] = BreakClassBits::KINSOKU_NO_START;
    lut[b';' as usize] = BreakClassBits::KINSOKU_NO_START;
    lut[b')' as usize] = BreakClassBits::KINSOKU_NO_START;
    lut[b']' as usize] = BreakClassBits::KINSOKU_NO_START;
    lut[b'}' as usize] = BreakClassBits::KINSOKU_NO_START;
    lut[b'%' as usize] = BreakClassBits::KINSOKU_NO_START;
    lut[b'(' as usize] = BreakClassBits::KINSOKU_NO_END;
    lut[b'[' as usize] = BreakClassBits::KINSOKU_NO_END;
    lut[b'{' as usize] = BreakClassBits::KINSOKU_NO_END;
    lut[b'$' as usize] = BreakClassBits::KINSOKU_NO_END;
    lut
}

const ASCII_BREAK_LUT: [u8; 128] = build_ascii_break_lut();

#[inline(always)]
pub fn classify_char_break(ch: char) -> BreakClassBits {
    let cp = ch as u32;
    if cp < 128 {
        return BreakClassBits(ASCII_BREAK_LUT[cp as usize]);
    }
    match ch {
        '\u{00A0}' | '\u{3000}' => BreakClassBits(BreakClassBits::SPACE),
        '\u{200B}' => BreakClassBits(BreakClassBits::BREAK_AFTER_PUNCT),
        '\u{201D}' | '\u{2019}' | '\u{3002}' | '\u{FF0C}' | '\u{3001}' | '\u{FF01}'
        | '\u{FF1F}' | '\u{FF09}' | '\u{3011}' | '\u{300B}' | '\u{300D}' | '\u{300F}' => {
            BreakClassBits(BreakClassBits::KINSOKU_NO_START)
        }
        '\u{201C}' | '\u{2018}' | '\u{FF08}' | '\u{3010}' | '\u{300A}' | '\u{300C}'
        | '\u{300E}' => BreakClassBits(BreakClassBits::KINSOKU_NO_END),
        _ => {
            let is_hangul = (0xAC00..=0xD7A3).contains(&cp)
                || (0x1100..=0x11FF).contains(&cp)
                || (0x3130..=0x318F).contains(&cp)
                || (0xA960..=0xA97F).contains(&cp)
                || (0xD7B0..=0xD7FF).contains(&cp);
            if is_hangul {
                BreakClassBits(BreakClassBits::CJK_SYLLABLE | BreakClassBits::HANGUL_SYLLABLE)
            } else if is_wide_cjk(cp) {
                BreakClassBits(BreakClassBits::CJK_SYLLABLE)
            } else {
                BreakClassBits(0)
            }
        }
    }
}

#[inline(always)]
pub fn can_break_between(prev: BreakClassBits, next: BreakClassBits) -> bool {
    if prev.has(BreakClassBits::HARD_BR) || next.has(BreakClassBits::HARD_BR) {
        return false;
    }
    if next.has(BreakClassBits::KINSOKU_NO_START) || prev.has(BreakClassBits::KINSOKU_NO_END) {
        return false;
    }
    if prev.has(BreakClassBits::SPACE | BreakClassBits::TAB | BreakClassBits::BREAK_AFTER_PUNCT) {
        return true;
    }
    if prev.has(BreakClassBits::CJK_SYLLABLE) || next.has(BreakClassBits::CJK_SYLLABLE) {
        return true;
    }
    false
}

pub struct AutoNumberTracker {
    counters: [u32; 9],
    active_scheme: [String; 9],
    initialized: [bool; 9],
}

impl Default for AutoNumberTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl AutoNumberTracker {
    pub fn new() -> Self {
        Self {
            counters: [0; 9],
            active_scheme: Default::default(),
            initialized: [false; 9],
        }
    }

    pub fn next_prefix(
        &mut self,
        level: u8,
        mode: &BulletMode,
        has_visible_content: bool,
    ) -> Option<String> {
        let lvl = (level.min(8)) as usize;
        for deeper in (lvl + 1)..9 {
            self.initialized[deeper] = false;
            self.counters[deeper] = 0;
            self.active_scheme[deeper].clear();
        }
        if !has_visible_content {
            return None;
        }
        match mode {
            BulletMode::None => {
                self.initialized[lvl] = false;
                None
            }
            BulletMode::Picture { .. } => {
                self.initialized[lvl] = false;
                Some("\u{25AA}".to_string())
            }
            BulletMode::Char(ch) => {
                self.initialized[lvl] = false;
                Some(ch.to_string())
            }
            BulletMode::AutoNum { scheme, start_at } => {
                if !self.initialized[lvl] || self.active_scheme[lvl] != *scheme {
                    self.initialized[lvl] = true;
                    self.active_scheme[lvl] = scheme.clone();
                    self.counters[lvl] = (*start_at).max(1);
                } else {
                    self.counters[lvl] = self.counters[lvl].saturating_add(1);
                }
                Some(format_auto_number(scheme, self.counters[lvl]))
            }
        }
    }
}

pub fn resolve_next_tab_x(
    cur_x_emu: f64,
    left_origin_emu: f64,
    def_tab_sz: Emu,
    tab_stops: &[(Emu, TextAlign)],
) -> f64 {
    let rel_x = (cur_x_emu - left_origin_emu).max(0.0);
    let mut best_explicit: Option<f64> = None;
    for &(pos, _align) in tab_stops {
        let p = pos.0 as f64;
        if p > rel_x + 635.0 {
            best_explicit = Some(match best_explicit {
                Some(cur_best) => cur_best.min(p),
                None => p,
            });
        }
    }
    if let Some(exp) = best_explicit {
        return left_origin_emu + exp;
    }
    let step = (def_tab_sz.0.max(91_440)) as f64;
    let next_slot = ((rel_x / step).floor() + 1.0) * step;
    left_origin_emu + next_slot
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KoreanWordBreak {
    /// Breaks at any Hangul syllable boundary (CJK `word-break: break-all`).
    BreakAll,
    /// Preserves Hangul eojeol words and attached particles (`word-break: keep-all`).
    KeepAll,
}

impl Default for KoreanWordBreak {
    fn default() -> Self {
        Self::BreakAll
    }
}

#[inline(always)]
pub fn can_break_between_with_korean(
    prev: BreakClassBits,
    next: BreakClassBits,
    korean_mode: KoreanWordBreak,
) -> bool {
    if korean_mode == KoreanWordBreak::KeepAll {
        if prev.has(BreakClassBits::HARD_BR) || next.has(BreakClassBits::HARD_BR) {
            return false;
        }
        if next.has(BreakClassBits::KINSOKU_NO_START) || prev.has(BreakClassBits::KINSOKU_NO_END) {
            return false;
        }
        if prev.has(BreakClassBits::SPACE | BreakClassBits::TAB | BreakClassBits::BREAK_AFTER_PUNCT)
        {
            return true;
        }
        if prev.has(BreakClassBits::HANGUL_SYLLABLE) || next.has(BreakClassBits::HANGUL_SYLLABLE) {
            return false;
        }
    }
    can_break_between(prev, next)
}
