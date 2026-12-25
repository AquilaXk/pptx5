//! SWAR (SIMD Within A Register) 8-Byte XML Scanner, Fast Entity Decoder,
//! ASCII Numeric Parser, and 64-Bit Structural Tag Bloom Filter.
//!
//! Operates 100% in safe Rust (`#![forbid(unsafe_code)]`) using `u64::from_ne_bytes`
//! word loads and Mycroft's `has_zero_byte` bit-parallel predicates to locate XML
//! structural delimiters (`<`, `>`, `&`, `"`, `'`, whitespace) 8 bytes per step.

const LO_BITS: u64 = 0x0101_0101_0101_0101;
const HI_BITS: u64 = 0x8080_8080_8080_8080;
const MASK_7F: u64 = 0x7F7F_7F7F_7F7F_7F7F;

#[inline(always)]
pub const fn splat_byte(b: u8) -> u64 {
    (b as u64).wrapping_mul(LO_BITS)
}

/// Returns an exact, borrow-free bitmask with the MSB (0x80) set in every byte lane of `word`
/// equal to `0` (safe for multi-lane `.count_ones()` even on adjacent `0x00`/`0x01` lanes).
#[inline(always)]
pub const fn has_zero_byte_mask(word: u64) -> u64 {
    let lo = (word & MASK_7F).wrapping_add(MASK_7F);
    !(lo | word | MASK_7F) & HI_BITS
}

/// Returns a bitmask with the MSB (0x80) set in every byte lane of `word` equal to `target`.
#[inline(always)]
pub const fn eq_byte_mask(word: u64, target: u8) -> u64 {
    has_zero_byte_mask(word ^ splat_byte(target))
}

/// Converts a SWAR MSB-mask into the lowest matching byte offset (0..=7) on little-endian
/// and big-endian platforms alike.
#[inline(always)]
pub const fn first_match_lane(mask: u64) -> usize {
    #[cfg(target_endian = "little")]
    {
        (mask.trailing_zeros() >> 3) as usize
    }
    #[cfg(target_endian = "big")]
    {
        (mask.leading_zeros() >> 3) as usize
    }
}

/// SWAR 8-byte scan for a single byte `needle` starting at `start`.
#[inline]
pub fn swar_find_byte(haystack: &[u8], start: usize, needle: u8) -> Option<usize> {
    let len = haystack.len();
    if start >= len {
        return None;
    }
    let mut i = start;
    let pat = splat_byte(needle);
    while i + 8 <= len {
        let word = u64::from_ne_bytes([
            haystack[i],
            haystack[i + 1],
            haystack[i + 2],
            haystack[i + 3],
            haystack[i + 4],
            haystack[i + 5],
            haystack[i + 6],
            haystack[i + 7],
        ]);
        let m = has_zero_byte_mask(word ^ pat);
        if m != 0 {
            return Some(i + first_match_lane(m));
        }
        i += 8;
    }
    while i < len {
        if haystack[i] == needle {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// SWAR 8-byte scan for either `b1` or `b2` starting at `start`.
#[inline]
pub fn swar_find_either2(haystack: &[u8], start: usize, b1: u8, b2: u8) -> Option<usize> {
    let len = haystack.len();
    if start >= len {
        return None;
    }
    let mut i = start;
    let p1 = splat_byte(b1);
    let p2 = splat_byte(b2);
    while i + 8 <= len {
        let word = u64::from_ne_bytes([
            haystack[i],
            haystack[i + 1],
            haystack[i + 2],
            haystack[i + 3],
            haystack[i + 4],
            haystack[i + 5],
            haystack[i + 6],
            haystack[i + 7],
        ]);
        let m = has_zero_byte_mask(word ^ p1) | has_zero_byte_mask(word ^ p2);
        if m != 0 {
            return Some(i + first_match_lane(m));
        }
        i += 8;
    }
    while i < len {
        let c = haystack[i];
        if c == b1 || c == b2 {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// SWAR 8-byte scan for any of three bytes `b1`, `b2`, `b3` (e.g. `<`, `&`, `]`).
#[inline]
pub fn swar_find_any3(haystack: &[u8], start: usize, b1: u8, b2: u8, b3: u8) -> Option<usize> {
    let len = haystack.len();
    if start >= len {
        return None;
    }
    let mut i = start;
    let p1 = splat_byte(b1);
    let p2 = splat_byte(b2);
    let p3 = splat_byte(b3);
    while i + 8 <= len {
        let word = u64::from_ne_bytes([
            haystack[i],
            haystack[i + 1],
            haystack[i + 2],
            haystack[i + 3],
            haystack[i + 4],
            haystack[i + 5],
            haystack[i + 6],
            haystack[i + 7],
        ]);
        let m = has_zero_byte_mask(word ^ p1)
            | has_zero_byte_mask(word ^ p2)
            | has_zero_byte_mask(word ^ p3);
        if m != 0 {
            return Some(i + first_match_lane(m));
        }
        i += 8;
    }
    while i < len {
        let c = haystack[i];
        if c == b1 || c == b2 || c == b3 {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// SWAR 8-byte skip over ASCII XML whitespace (`' '`, `'\t'`, `'\n'`, `'\r'`).
#[inline]
pub fn swar_skip_ws(haystack: &[u8], start: usize) -> usize {
    let len = haystack.len();
    let mut i = start;
    let p_sp = splat_byte(b' ');
    let p_tb = splat_byte(b'\t');
    let p_nl = splat_byte(b'\n');
    let p_cr = splat_byte(b'\r');
    while i + 8 <= len {
        let word = u64::from_ne_bytes([
            haystack[i],
            haystack[i + 1],
            haystack[i + 2],
            haystack[i + 3],
            haystack[i + 4],
            haystack[i + 5],
            haystack[i + 6],
            haystack[i + 7],
        ]);
        let ws = has_zero_byte_mask(word ^ p_sp)
            | has_zero_byte_mask(word ^ p_tb)
            | has_zero_byte_mask(word ^ p_nl)
            | has_zero_byte_mask(word ^ p_cr);
        let non_ws = (!ws) & HI_BITS;
        if non_ws != 0 {
            return i + first_match_lane(non_ws);
        }
        i += 8;
    }
    while i < len && matches!(haystack[i], b' ' | b'\t' | b'\n' | b'\r') {
        i += 1;
    }
    i
}

/// SWAR scan for the end of an XML tag/attribute name (stops at whitespace, `=`, `/`, `>`, `?`).
#[inline]
pub fn swar_scan_name_end(haystack: &[u8], start: usize) -> usize {
    let len = haystack.len();
    let mut i = start;
    let p_sp = splat_byte(b' ');
    let p_tb = splat_byte(b'\t');
    let p_nl = splat_byte(b'\n');
    let p_cr = splat_byte(b'\r');
    let p_eq = splat_byte(b'=');
    let p_sl = splat_byte(b'/');
    let p_gt = splat_byte(b'>');
    let p_qm = splat_byte(b'?');
    while i + 8 <= len {
        let word = u64::from_ne_bytes([
            haystack[i],
            haystack[i + 1],
            haystack[i + 2],
            haystack[i + 3],
            haystack[i + 4],
            haystack[i + 5],
            haystack[i + 6],
            haystack[i + 7],
        ]);
        let stop = has_zero_byte_mask(word ^ p_sp)
            | has_zero_byte_mask(word ^ p_tb)
            | has_zero_byte_mask(word ^ p_nl)
            | has_zero_byte_mask(word ^ p_cr)
            | has_zero_byte_mask(word ^ p_eq)
            | has_zero_byte_mask(word ^ p_sl)
            | has_zero_byte_mask(word ^ p_gt)
            | has_zero_byte_mask(word ^ p_qm);
        if stop != 0 {
            return i + first_match_lane(stop);
        }
        i += 8;
    }
    while i < len
        && !matches!(
            haystack[i],
            b' ' | b'\t' | b'\n' | b'\r' | b'=' | b'/' | b'>' | b'?'
        )
    {
        i += 1;
    }
    i
}

/// Scans XML text content rapidly using SWAR for `&` entity decoding.
/// Returns `std::borrow::Cow::Borrowed` with zero allocation when no `&` occurs.
pub fn decode_xml_entities_fast(input: &str) -> std::borrow::Cow<'_, str> {
    let bytes = input.as_bytes();
    let first_amp = match swar_find_byte(bytes, 0, b'&') {
        Some(pos) => pos,
        None => return std::borrow::Cow::Borrowed(input),
    };
    let mut out = String::with_capacity(input.len());
    out.push_str(&input[..first_amp]);
    let mut i = first_amp;
    let len = bytes.len();
    while i < len {
        if bytes[i] == b'&' {
            if let Some(semi) = swar_find_byte(bytes, i + 1, b';') {
                if semi - i <= 12 {
                    let ent = &input[i + 1..semi];
                    if let Some(decoded) = resolve_single_entity(ent) {
                        out.push(decoded);
                        i = semi + 1;
                        continue;
                    }
                }
            }
            out.push('&');
            i += 1;
        } else {
            let next_amp = swar_find_byte(bytes, i, b'&').unwrap_or(len);
            out.push_str(&input[i..next_amp]);
            i = next_amp;
        }
    }
    std::borrow::Cow::Owned(out)
}

#[inline]
fn resolve_single_entity(ent: &str) -> Option<char> {
    match ent {
        "lt" => Some('<'),
        "gt" => Some('>'),
        "amp" => Some('&'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => {
            let rest = ent.strip_prefix('#')?;
            let cp = if let Some(hex) = rest.strip_prefix('x').or_else(|| rest.strip_prefix('X')) {
                u32::from_str_radix(hex, 16).ok()?
            } else {
                rest.parse::<u32>().ok()?
            };
            // Reject forbidden XML 1.0 control chars except TAB/LF/CR
            if cp == 0 || (cp < 0x20 && !matches!(cp, 0x09 | 0x0A | 0x0D)) {
                return None;
            }
            char::from_u32(cp)
        }
    }
}

/// Fast ASCII signed 64-bit integer parser (e.g. EMU coordinates) avoiding `str::parse` overhead.
#[inline]
pub fn parse_i64_fast(bytes: &[u8]) -> Option<i64> {
    let mut i = swar_skip_ws(bytes, 0);
    if i >= bytes.len() {
        return None;
    }
    let neg = if bytes[i] == b'-' {
        i += 1;
        true
    } else if bytes[i] == b'+' {
        i += 1;
        false
    } else {
        false
    };
    if i >= bytes.len() || !bytes[i].is_ascii_digit() {
        return None;
    }
    let mut acc: i64 = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if !b.is_ascii_digit() {
            break;
        }
        let d = (b - b'0') as i64;
        acc = acc.checked_mul(10)?;
        acc = if neg {
            acc.checked_sub(d)?
        } else {
            acc.checked_add(d)?
        };
        i += 1;
    }
    let tail = swar_skip_ws(bytes, i);
    if tail != bytes.len() {
        return None;
    }
    Some(acc)
}

/// Fast branchless 6-character hex RGB parser (`RRGGBB`) using bit-parallel ASCII nibbles.
#[inline]
pub fn parse_hex_rgb24_fast(bytes: &[u8]) -> Option<(u8, u8, u8)> {
    let s = if bytes.first() == Some(&b'#') {
        &bytes[1..]
    } else {
        bytes
    };
    if s.len() != 6 {
        return None;
    }
    #[inline(always)]
    fn hex_nibble(b: u8) -> Option<u8> {
        match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            b'A'..=b'F' => Some(b - b'A' + 10),
            _ => None,
        }
    }
    let r = (hex_nibble(s[0])? << 4) | hex_nibble(s[1])?;
    let g = (hex_nibble(s[2])? << 4) | hex_nibble(s[3])?;
    let b = (hex_nibble(s[4])? << 4) | hex_nibble(s[5])?;
    Some((r, g, b))
}

/// 64-bit structural Bloom filter for O(1) negative lookups of child tag names inside an XML subtree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(transparent)]
pub struct TagBloom64(pub u64);

impl TagBloom64 {
    pub const EMPTY: Self = Self(0);

    #[inline(always)]
    pub const fn tag_mask(local_name: &[u8]) -> u64 {
        let mut h1: u64 = 0xcbf2_9ce4_8422_2325;
        let mut h2: u64 = 0x9e37_79b9_7f4a_7c15;
        let mut i = 0usize;
        while i < local_name.len() {
            let b = local_name[i] as u64;
            h1 ^= b;
            h1 = h1.wrapping_mul(0x0000_0100_0000_01b3);
            h2 = h2.wrapping_mul(31).wrapping_add(b.wrapping_add(17));
            i += 1;
        }
        let b1 = 1u64 << (h1 & 63);
        let b2 = 1u64 << ((h2 >> 5) & 63);
        b1 | b2
    }

    #[inline(always)]
    pub fn insert(&mut self, local_name: &[u8]) {
        self.0 |= Self::tag_mask(local_name);
    }

    #[inline(always)]
    pub const fn might_contain(self, local_name: &[u8]) -> bool {
        let m = Self::tag_mask(local_name);
        (self.0 & m) == m
    }

    #[inline(always)]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    #[inline(always)]
    pub const fn count_bits(self) -> u32 {
        self.0.count_ones()
    }
}

/// Pre-scans an XML buffer using SWAR to count `<` opening tags, `&` entities, and compute a
/// 64-bit `TagBloom64` summary in a single linear pass.
#[derive(Debug, Clone, Copy, Default)]
pub struct XmlSwarStats {
    pub open_angle_count: usize,
    pub entity_amp_count: usize,
    pub quote_count: usize,
    pub line_count: usize,
    pub tag_bloom: TagBloom64,
}

pub fn prescan_xml_swar(bytes: &[u8]) -> XmlSwarStats {
    let mut stats = XmlSwarStats {
        line_count: 1,
        ..XmlSwarStats::default()
    };
    let len = bytes.len();
    let mut i = 0usize;
    let p_lt = splat_byte(b'<');
    let p_amp = splat_byte(b'&');
    let p_qt = splat_byte(b'"');
    let p_nl = splat_byte(b'\n');

    while i + 8 <= len {
        let word = u64::from_ne_bytes([
            bytes[i],
            bytes[i + 1],
            bytes[i + 2],
            bytes[i + 3],
            bytes[i + 4],
            bytes[i + 5],
            bytes[i + 6],
            bytes[i + 7],
        ]);
        let m_lt = has_zero_byte_mask(word ^ p_lt);
        let m_amp = has_zero_byte_mask(word ^ p_amp);
        let m_qt = has_zero_byte_mask(word ^ p_qt);
        let m_nl = has_zero_byte_mask(word ^ p_nl);

        stats.open_angle_count += m_lt.count_ones() as usize;
        stats.entity_amp_count += m_amp.count_ones() as usize;
        stats.quote_count += m_qt.count_ones() as usize;
        stats.line_count += m_nl.count_ones() as usize;

        if m_lt != 0 {
            let mut rem = m_lt;
            while rem != 0 {
                let lane = first_match_lane(rem);
                let pos = i + lane;
                if pos + 1 < len && !matches!(bytes[pos + 1], b'/' | b'!' | b'?') {
                    let name_start = pos + 1;
                    let name_end = swar_scan_name_end(bytes, name_start);
                    if name_end > name_start {
                        let raw_name = &bytes[name_start..name_end];
                        let local = match raw_name.iter().position(|&b| b == b':') {
                            Some(c) => &raw_name[c + 1..],
                            None => raw_name,
                        };
                        stats.tag_bloom.insert(local);
                    }
                }
                #[cfg(target_endian = "little")]
                {
                    rem &= rem - 1;
                }
                #[cfg(target_endian = "big")]
                {
                    rem ^= 1u64 << (63 - rem.leading_zeros());
                }
            }
        }
        i += 8;
    }

    while i < len {
        match bytes[i] {
            b'<' => {
                stats.open_angle_count += 1;
                if i + 1 < len && !matches!(bytes[i + 1], b'/' | b'!' | b'?') {
                    let name_end = swar_scan_name_end(bytes, i + 1);
                    if name_end > i + 1 {
                        let raw_name = &bytes[i + 1..name_end];
                        let local = match raw_name.iter().position(|&b| b == b':') {
                            Some(c) => &raw_name[c + 1..],
                            None => raw_name,
                        };
                        stats.tag_bloom.insert(local);
                    }
                }
            }
            b'&' => stats.entity_amp_count += 1,
            b'"' => stats.quote_count += 1,
            b'\n' => stats.line_count += 1,
            _ => {}
        }
        i += 1;
    }

    stats
}

/// Computes exact 1-based `(line, column)` for a byte offset inside an XML buffer (for rich diagnostics).
pub fn byte_offset_to_line_col(bytes: &[u8], offset: usize) -> (usize, usize) {
    let clamped = offset.min(bytes.len());
    let mut line = 1usize;
    let mut last_nl = 0usize;
    let mut i = 0usize;
    let p_nl = splat_byte(b'\n');
    while i + 8 <= clamped {
        let word = u64::from_ne_bytes([
            bytes[i],
            bytes[i + 1],
            bytes[i + 2],
            bytes[i + 3],
            bytes[i + 4],
            bytes[i + 5],
            bytes[i + 6],
            bytes[i + 7],
        ]);
        let m = has_zero_byte_mask(word ^ p_nl);
        if m != 0 {
            let cnt = m.count_ones() as usize;
            line += cnt;
            // Find last newline in this 8-byte lane
            for k in (0..8).rev() {
                if bytes[i + k] == b'\n' {
                    last_nl = i + k + 1;
                    break;
                }
            }
        }
        i += 8;
    }
    while i < clamped {
        if bytes[i] == b'\n' {
            line += 1;
            last_nl = i + 1;
        }
        i += 1;
    }
    (line, clamped.saturating_sub(last_nl) + 1)
}
