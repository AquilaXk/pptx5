//! Advanced Pure-Rust Typography, East-Asian Kinsoku Shori (`禁則処理`),
//! UAX #14 Line-Breaking Opportunities, Optical Tracking, and OOXML Auto-Numbering
//! Formatter (Roman, Alpha, Circled, CJK Kanji, Korean Ganada, Arabic, Thai).

/// JIS X 4051 / OOXML East-Asian Kinsoku line-start prohibited characters (cannot start a new line).
#[inline]
pub fn is_kinsoku_no_start(ch: char) -> bool {
    matches!(
        ch,
        '、' | '。'
            | '，'
            | '．'
            | '・'
            | '：'
            | '；'
            | '？'
            | '！'
            | '゛'
            | '゜'
            | 'ヽ'
            | 'ヾ'
            | 'ゝ'
            | 'ゞ'
            | '々'
            | 'ー'
            | '）'
            | '］'
            | '｝'
            | '〉'
            | '》'
            | '」'
            | '』'
            | '】'
            | '〕'
            | '〗'
            | '〙'
            | '〛'
            | '”'
            | '’'
            | ')'
            | ']'
            | '}'
            | ','
            | '.'
            | ':'
            | ';'
            | '?'
            | '!'
            | 'ぁ'
            | 'ぃ'
            | 'ぅ'
            | 'ぇ'
            | 'ぉ'
            | 'っ'
            | 'ゃ'
            | 'ゅ'
            | 'ょ'
            | 'ゎ'
            | 'ァ'
            | 'ィ'
            | 'ゥ'
            | 'ェ'
            | 'ォ'
            | 'ッ'
            | 'ャ'
            | 'ュ'
            | 'ョ'
            | 'ヮ'
            | 'ヵ'
            | 'ヶ'
    )
}

/// JIS X 4051 / OOXML East-Asian Kinsoku line-end prohibited characters (cannot end a line).
#[inline]
pub fn is_kinsoku_no_end(ch: char) -> bool {
    matches!(
        ch,
        '（' | '［'
            | '｛'
            | '〈'
            | '《'
            | '「'
            | '『'
            | '【'
            | '〔'
            | '〖'
            | '〘'
            | '〚'
            | '“'
            | '‘'
            | '￥'
            | '＄'
            | '￡'
            | '＃'
            | '('
            | '['
            | '{'
            | '$'
            | '₩'
            | '¥'
    )
}

/// Characters eligible for East-Asian hanging punctuation (`eaLnBrk` + `hangingPunct`).
#[inline]
pub fn is_hanging_punctuation(ch: char) -> bool {
    matches!(ch, '、' | '。' | '，' | '．' | ',' | '.')
}

/// UAX #14-aligned line-break opportunity classification between adjacent characters `(prev, next)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineBreakOpportunity {
    Mandatory,
    Allowed,
    Prohibited,
}

/// Evaluates whether a line break is mandatory, allowed, or prohibited between `prev` and `next`,
/// honoring `ea_kinsoku` and `latin_word_wrap` flags from `a:bodyPr`.
pub fn evaluate_line_break_pair(
    prev: char,
    next: char,
    ea_kinsoku: bool,
    latin_word_wrap: bool,
) -> LineBreakOpportunity {
    if prev == '\n' || prev == '\u{000B}' || prev == '\u{2028}' {
        return LineBreakOpportunity::Mandatory;
    }
    // Non-breaking spaces and Word Joiner prohibit breaks
    if matches!(prev, '\u{00A0}' | '\u{2060}' | '\u{FEFF}')
        || matches!(next, '\u{00A0}' | '\u{2060}' | '\u{FEFF}')
    {
        return LineBreakOpportunity::Prohibited;
    }
    if ea_kinsoku && (is_kinsoku_no_start(next) || is_kinsoku_no_end(prev)) {
        return LineBreakOpportunity::Prohibited;
    }
    // Spaces & soft hyphens allow breaks
    if prev == ' ' || prev == '\t' || prev == '\u{00AD}' || prev == '\u{200B}' {
        return LineBreakOpportunity::Allowed;
    }
    // Break after hyphen/slash when followed by non-digit
    if matches!(prev, '-' | '/' | '\u{2010}' | '\u{2013}' | '\u{2014}') && !next.is_ascii_digit() {
        return LineBreakOpportunity::Allowed;
    }
    let prev_cjk = is_cjk_ideograph_or_kana(prev);
    let next_cjk = is_cjk_ideograph_or_kana(next);
    if prev_cjk || next_cjk {
        return LineBreakOpportunity::Allowed;
    }
    if !latin_word_wrap {
        return LineBreakOpportunity::Allowed;
    }
    LineBreakOpportunity::Prohibited
}

#[inline]
fn is_cjk_ideograph_or_kana(ch: char) -> bool {
    let cp = ch as u32;
    (0x3040..=0x30FF).contains(&cp)
        || (0x3400..=0x4DBF).contains(&cp)
        || (0x4E00..=0x9FFF).contains(&cp)
        || (0xF900..=0xFAFF).contains(&cp)
        || (0xAC00..=0xD7AF).contains(&cp)
}

/// Computes optical inter-character tracking adjustments (in 1/1000 em) for classic Latin kerning pairs
/// when the underlying font omits `GPOS`/`kern` tables (e.g. minimalist embedded subset fonts).
pub fn fallback_optical_kern_1000em(left: char, right: char) -> i32 {
    match (left, right) {
        ('A', 'V') | ('V', 'A') | ('A', 'W') | ('W', 'A') | ('A', 'Y') | ('Y', 'A') => -75,
        ('A', 'T') | ('T', 'A') => -65,
        ('T', 'o') | ('T', 'e') | ('T', 'a') | ('T', 'r') | ('T', 'u') => -60,
        ('V', 'o') | ('V', 'e') | ('V', 'a') | ('W', 'o') | ('W', 'e') | ('W', 'a') => -55,
        ('Y', 'o') | ('Y', 'e') | ('Y', 'a') | ('P', 'A') | ('F', 'A') => -55,
        ('L', 'T') | ('L', 'V') | ('L', 'W') | ('L', 'Y') => -70,
        ('f', 'i') | ('f', 'l') | ('r', '.') | ('r', ',') | ('v', '.') | ('w', '.') => -40,
        ('K', 'o') | ('K', 'e') | ('k', 'o') | ('k', 'e') => -35,
        _ => 0,
    }
}

/// Formats an OOXML `a:buAutoNum` bullet sequence across all standard ECMA-376 Part 1 §20.1.10.61
/// numbering schemes (`arabicPeriod`, `romanUcPeriod`, `alphaLcParenR`, `circleNumDbPlain`,
/// `ea1JpnChsDbPeriod`, `koreanGanada`, etc.).
pub fn format_ooxml_autonum(scheme: &str, number: u32) -> String {
    let n = number.max(1);
    match scheme {
        "arabicPeriod" => format!("{}.", n),
        "arabicParenR" => format!("{})", n),
        "arabicParenBoth" => format!("({})", n),
        "arabicPlain" => format!("{}", n),
        "arabicDbPeriod" => format!("{}.", to_fullwidth_digits(n)),
        "arabicDbPlain" => to_fullwidth_digits(n),
        "alphaUcPeriod" => format!("{}.", to_alpha(n, true)),
        "alphaLcPeriod" => format!("{}.", to_alpha(n, false)),
        "alphaUcParenR" => format!("{})", to_alpha(n, true)),
        "alphaLcParenR" => format!("{})", to_alpha(n, false)),
        "alphaUcParenBoth" => format!("({})", to_alpha(n, true)),
        "alphaLcParenBoth" => format!("({})", to_alpha(n, false)),
        "romanUcPeriod" => format!("{}.", to_roman(n, true)),
        "romanLcPeriod" => format!("{}.", to_roman(n, false)),
        "romanUcParenR" => format!("{})", to_roman(n, true)),
        "romanLcParenR" => format!("{})", to_roman(n, false)),
        "romanUcParenBoth" => format!("({})", to_roman(n, true)),
        "romanLcParenBoth" => format!("({})", to_roman(n, false)),
        "circleNumDbPlain" | "circleNumWdWhitePlain" => to_circled_num(n),
        "circleNumWdBlackPlain" => to_black_circled_num(n),
        "ea1ChsPeriod" | "ea1ChtPeriod" | "ea1JpnChsDbPeriod" => format!("{}.", to_cjk_numeral(n)),
        "ea1ChsPlain" | "ea1ChtPlain" => to_cjk_numeral(n),
        "ea1JpnKorPeriod" | "koreanGanada" => format!("{}.", to_korean_ganada(n)),
        "ea1JpnKorPlain" => to_korean_ganada(n),
        _ => format!("{}.", n),
    }
}

fn to_alpha(mut n: u32, upper: bool) -> String {
    let mut chars = Vec::new();
    let base = if upper { b'A' } else { b'a' };
    while n > 0 {
        n -= 1;
        chars.push((base + (n % 26) as u8) as char);
        n /= 26;
    }
    chars.reverse();
    chars.into_iter().collect()
}

fn to_roman(mut n: u32, upper: bool) -> String {
    if n >= 4000 {
        return n.to_string();
    }
    const TABLE: [(u32, &str); 13] = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut out = String::new();
    for &(val, sym) in &TABLE {
        while n >= val {
            out.push_str(sym);
            n -= val;
        }
    }
    if upper {
        out
    } else {
        out.to_ascii_lowercase()
    }
}

fn to_fullwidth_digits(n: u32) -> String {
    n.to_string()
        .chars()
        .map(|c| {
            if c.is_ascii_digit() {
                char::from_u32(0xFF10 + (c as u32 - '0' as u32)).unwrap_or(c)
            } else {
                c
            }
        })
        .collect()
}

fn to_circled_num(n: u32) -> String {
    if (1..=20).contains(&n) {
        char::from_u32(0x2460 + n - 1)
            .map(|c| c.to_string())
            .unwrap_or_else(|| format!("({})", n))
    } else {
        format!("({})", n)
    }
}

fn to_black_circled_num(n: u32) -> String {
    if (1..=10).contains(&n) {
        char::from_u32(0x2776 + n - 1)
            .map(|c| c.to_string())
            .unwrap_or_else(|| format!("({})", n))
    } else {
        format!("({})", n)
    }
}

fn to_cjk_numeral(n: u32) -> String {
    const DIGITS: [char; 10] = ['零', '一', '二', '三', '四', '五', '六', '七', '八', '九'];
    if n < 10 {
        return DIGITS[n as usize].to_string();
    }
    if n < 100 {
        let tens = (n / 10) as usize;
        let ones = (n % 10) as usize;
        let mut s = String::new();
        if tens > 1 {
            s.push(DIGITS[tens]);
        }
        s.push('十');
        if ones > 0 {
            s.push(DIGITS[ones]);
        }
        return s;
    }
    n.to_string()
}

fn to_korean_ganada(n: u32) -> String {
    const GANADA: [char; 14] = [
        '가', '나', '다', '라', '마', '바', '사', '아', '자', '차', '카', '타', '파', '하',
    ];
    let idx = ((n - 1) as usize) % GANADA.len();
    GANADA[idx].to_string()
}

/// Computes horizontal East-Asian / Latin justification stretch adjustments for a wrapped line.
pub fn compute_justified_word_gaps(
    line_advance_emu: f64,
    target_width_emu: f64,
    space_count: usize,
    glyph_count: usize,
    is_last_line_of_para: bool,
) -> (f64, f64) {
    if is_last_line_of_para || target_width_emu <= line_advance_emu + 1_000.0 {
        return (0.0, 0.0);
    }
    let slack = target_width_emu - line_advance_emu;
    if space_count > 0 {
        let per_space = (slack / (space_count as f64)).min(target_width_emu * 0.15);
        (per_space, 0.0)
    } else if glyph_count > 1 {
        // Distributed character tracking fallback for CJK/no-space lines
        let per_glyph = (slack / ((glyph_count - 1) as f64)).min(target_width_emu * 0.05);
        (0.0, per_glyph)
    } else {
        (0.0, 0.0)
    }
}
