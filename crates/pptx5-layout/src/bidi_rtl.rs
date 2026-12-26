//! Pure-Rust Unicode Bidirectional Algorithm (UAX#9 subset) for Hebrew/Arabic RTL
//! paragraph detection, embedding-level resolution, paired bracket mirroring, and visual reordering.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BidiClass {
    L,
    R,
    En,
    EsEt,
    Neutral,
}

#[inline]
pub fn is_rtl_codepoint(ch: char) -> bool {
    let cp = ch as u32;
    (0x0590..=0x05FF).contains(&cp)
        || (0x0600..=0x06FF).contains(&cp)
        || (0x0750..=0x077F).contains(&cp)
        || (0x08A0..=0x08FF).contains(&cp)
        || (0xFB1D..=0xFB4F).contains(&cp)
        || (0xFB50..=0xFDFF).contains(&cp)
        || (0xFE70..=0xFEFF).contains(&cp)
}

#[inline]
fn classify_bidi_char(ch: char) -> BidiClass {
    if is_rtl_codepoint(ch) {
        return BidiClass::R;
    }
    if ch.is_ascii_digit()
        || ('\u{0660}'..='\u{0669}').contains(&ch)
        || ('\u{06F0}'..='\u{06F9}').contains(&ch)
    {
        return BidiClass::En;
    }
    if matches!(ch, '+' | '-' | '/' | '.' | ',' | ':' | '%') {
        return BidiClass::EsEt;
    }
    if ch.is_alphabetic() {
        return BidiClass::L;
    }
    BidiClass::Neutral
}

pub fn mirror_rtl_bracket(ch: char) -> char {
    match ch {
        '(' => ')',
        ')' => '(',
        '[' => ']',
        ']' => '[',
        '{' => '}',
        '}' => '{',
        '<' => '>',
        '>' => '<',
        '\u{00AB}' => '\u{00BB}',
        '\u{00BB}' => '\u{00AB}',
        other => other,
    }
}

pub fn paragraph_has_strong_rtl<I>(chars: I) -> bool
where
    I: IntoIterator<Item = char>,
{
    let mut rtl_count = 0usize;
    let mut ltr_count = 0usize;
    for ch in chars {
        match classify_bidi_char(ch) {
            BidiClass::R => rtl_count += 1,
            BidiClass::L => ltr_count += 1,
            _ => {}
        }
    }
    rtl_count > 0 && rtl_count >= ltr_count
}

pub fn compute_visual_bidi_order(chars: &[char], base_rtl: bool) -> Vec<(usize, bool)> {
    let n = chars.len();
    if n == 0 {
        return Vec::new();
    }
    let mut classes: Vec<BidiClass> = chars.iter().copied().map(classify_bidi_char).collect();
    let has_any_rtl = base_rtl || classes.contains(&BidiClass::R);
    if !has_any_rtl {
        return (0..n).map(|i| (i, false)).collect();
    }

    let mut last_strong = if base_rtl { BidiClass::R } else { BidiClass::L };
    for c in &mut classes {
        if *c == BidiClass::R || *c == BidiClass::L {
            last_strong = *c;
        } else if *c == BidiClass::En && last_strong == BidiClass::L {
            *c = BidiClass::L;
        }
    }

    for i in 0..n {
        if classes[i] == BidiClass::EsEt {
            let prev = if i > 0 {
                classes[i - 1]
            } else {
                BidiClass::Neutral
            };
            let next = if i + 1 < n {
                classes[i + 1]
            } else {
                BidiClass::Neutral
            };
            if prev == BidiClass::En && next == BidiClass::En {
                classes[i] = BidiClass::En;
            } else if (prev == BidiClass::L || prev == BidiClass::En)
                && (next == BidiClass::L || next == BidiClass::En)
            {
                classes[i] = BidiClass::L;
            } else {
                classes[i] = BidiClass::Neutral;
            }
        }
    }

    // UAX #9 Rule N0 (Paired Bracket Algorithm): resolve paired brackets `()`, `[]`, `{}`
    // to the strong direction enclosed inside the pair when present, preventing closing
    // brackets of an embedded LTR phrase in an RTL paragraph from flipping to RTL.
    let mut bracket_stack: Vec<(usize, char)> = Vec::new();
    let mut bracket_pairs: Vec<(usize, usize)> = Vec::new();
    for (idx, &ch) in chars.iter().enumerate() {
        if matches!(ch, '(' | '[' | '{') {
            if bracket_stack.len() < 64 {
                bracket_stack.push((idx, ch));
            }
        } else if matches!(ch, ')' | ']' | '}') {
            let expected_open = match ch {
                ')' => '(',
                ']' => '[',
                '}' => '{',
                _ => '\0',
            };
            if let Some(pos) = bracket_stack
                .iter()
                .rposition(|&(_, open_ch)| open_ch == expected_open)
            {
                let (open_idx, _) = bracket_stack[pos];
                bracket_stack.truncate(pos);
                bracket_pairs.push((open_idx, idx));
            }
        }
    }
    bracket_pairs.sort_by_key(|&(o, _)| o);
    let base_dir = if base_rtl { BidiClass::R } else { BidiClass::L };
    let opp_dir = if base_rtl { BidiClass::L } else { BidiClass::R };
    for &(open_idx, close_idx) in &bracket_pairs {
        let mut has_base = false;
        let mut has_opp = false;
        for &c in &classes[(open_idx + 1)..close_idx] {
            let eff = match c {
                BidiClass::R => Some(BidiClass::R),
                BidiClass::L | BidiClass::En => Some(BidiClass::L),
                _ => None,
            };
            if eff == Some(base_dir) {
                has_base = true;
            } else if eff == Some(opp_dir) {
                has_opp = true;
            }
        }
        if has_base {
            classes[open_idx] = base_dir;
            classes[close_idx] = base_dir;
        } else if has_opp {
            let ctx_dir = classes[..open_idx]
                .iter()
                .rev()
                .find_map(|&c| match c {
                    BidiClass::R => Some(BidiClass::R),
                    BidiClass::L | BidiClass::En => Some(BidiClass::L),
                    _ => None,
                })
                .unwrap_or(base_dir);
            let chosen = if ctx_dir == opp_dir {
                opp_dir
            } else {
                base_dir
            };
            classes[open_idx] = chosen;
            classes[close_idx] = chosen;
        }
    }

    let mut i = 0usize;
    while i < n {
        if classes[i] == BidiClass::Neutral {
            let start = i;
            while i < n && classes[i] == BidiClass::Neutral {
                i += 1;
            }
            let left_dir = if start == 0 {
                base_dir
            } else {
                match classes[start - 1] {
                    BidiClass::R => BidiClass::R,
                    BidiClass::L | BidiClass::En => {
                        if base_rtl && classes[start - 1] == BidiClass::En {
                            BidiClass::R
                        } else {
                            BidiClass::L
                        }
                    }
                    _ => base_dir,
                }
            };
            let right_dir = if i >= n {
                base_dir
            } else {
                match classes[i] {
                    BidiClass::R => BidiClass::R,
                    BidiClass::L | BidiClass::En => {
                        if base_rtl && classes[i] == BidiClass::En {
                            BidiClass::R
                        } else {
                            BidiClass::L
                        }
                    }
                    _ => base_dir,
                }
            };
            let resolved = if left_dir == right_dir {
                left_dir
            } else {
                base_dir
            };
            for slot in &mut classes[start..i] {
                *slot = resolved;
            }
        } else {
            i += 1;
        }
    }

    let mut levels = vec![0u8; n];
    let mut max_level = 0u8;
    for idx in 0..n {
        let lvl = if base_rtl {
            match classes[idx] {
                BidiClass::R => 1,
                BidiClass::L | BidiClass::En => 2,
                _ => 1,
            }
        } else {
            match classes[idx] {
                BidiClass::L => 0,
                BidiClass::R => 1,
                BidiClass::En => 2,
                _ => 0,
            }
        };
        levels[idx] = lvl;
        if lvl > max_level {
            max_level = lvl;
        }
    }

    let mut order: Vec<(usize, bool)> = (0..n)
        .map(|idx| (idx, (levels[idx] & 1) == 1 && classes[idx] == BidiClass::R))
        .collect();
    for idx in 0..n {
        if (levels[idx] & 1) == 1 && mirror_rtl_bracket(chars[idx]) != chars[idx] {
            order[idx].1 = true;
        }
    }

    let mut lvl = max_level;
    while lvl >= 1 {
        let mut s = 0usize;
        while s < n {
            if levels[order[s].0] >= lvl {
                let mut e = s + 1;
                while e < n && levels[order[e].0] >= lvl {
                    e += 1;
                }
                order[s..e].reverse();
                s = e;
            } else {
                s += 1;
            }
        }
        lvl -= 1;
    }

    order
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uax9_reorders_hebrew_and_preserves_ltr_numbers_and_english() {
        let src: Vec<char> = "שלום 123 עולם!".chars().collect();
        let ord = compute_visual_bidi_order(&src, true);
        let visual: String = ord
            .into_iter()
            .map(|(i, mir)| {
                if mir {
                    mirror_rtl_bracket(src[i])
                } else {
                    src[i]
                }
            })
            .collect();
        assert_eq!(visual, "!םלוע 123 םולש");

        let ltr_in_rtl: Vec<char> = "IMAGE BULLET-1".chars().collect();
        let ord2 = compute_visual_bidi_order(&ltr_in_rtl, true);
        let vis2: String = ord2.into_iter().map(|(i, _)| ltr_in_rtl[i]).collect();
        assert_eq!(vis2, "IMAGE BULLET-1");
    }
}
