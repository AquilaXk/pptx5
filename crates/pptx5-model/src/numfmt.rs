use crate::RgbColor;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormattedNumber {
    pub text: String,
    pub override_color: Option<RgbColor>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SectionDateKind {
    None,
    DateTime,
}

pub struct NumFmtFormatter;

impl NumFmtFormatter {
    pub fn format_value(
        val: f64,
        format_code: Option<&str>,
        fallback_percent: bool,
    ) -> FormattedNumber {
        let raw_code = match format_code {
            Some(s) if !s.trim().is_empty() && !s.trim().eq_ignore_ascii_case("General") => {
                s.trim()
            }
            _ => {
                if fallback_percent {
                    return FormattedNumber {
                        text: format!(
                            "{:.0}%",
                            val * if val.abs() <= 1.0001 && val != 0.0 {
                                100.0
                            } else {
                                1.0
                            }
                        ),
                        override_color: None,
                    };
                }
                return FormattedNumber {
                    text: format_general_number(val),
                    override_color: None,
                };
            }
        };

        let sections = split_numfmt_sections(raw_code);
        let (sec_str, auto_minus) = if val > 0.0 {
            (sections[0], false)
        } else if val < 0.0 {
            if sections.len() >= 2 {
                (sections[1], false)
            } else {
                (sections[0], true)
            }
        } else if sections.len() >= 3 {
            (sections[2], false)
        } else {
            (sections[0], false)
        };

        let (clean_sec, color) = strip_condition_and_color_tokens(sec_str);
        if detect_date_tokens(&clean_sec) == SectionDateKind::DateTime {
            return FormattedNumber {
                text: format_excel_serial_date(val.abs(), &clean_sec),
                override_color: color,
            };
        }

        let formatted = format_numeric_section(val, &clean_sec, auto_minus);
        FormattedNumber {
            text: formatted,
            override_color: color,
        }
    }
}

pub fn format_general_number(val: f64) -> String {
    if !val.is_finite() {
        return "0".to_string();
    }
    if val.abs() < 1e-11 {
        return "0".to_string();
    }
    let abs_v = val.abs();
    if abs_v >= 1.0e11 || (abs_v > 0.0 && abs_v < 1.0e-4) {
        return format!("{:.2E}", val);
    }
    let rounded = (val * 1_000_000.0).round() / 1_000_000.0;
    if (rounded - rounded.round()).abs() < 1e-7 {
        format!("{:.0}", rounded.round())
    } else {
        let s = format!("{:.4}", rounded);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn split_numfmt_sections(code: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut in_quotes = false;
    let mut in_brackets = false;
    let bytes = code.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\\' {
            i += 2;
            continue;
        }
        if b == b'"' && !in_brackets {
            in_quotes = !in_quotes;
        } else if b == b'[' && !in_quotes {
            in_brackets = true;
        } else if b == b']' && !in_quotes {
            in_brackets = false;
        } else if b == b';' && !in_quotes && !in_brackets {
            out.push(&code[start..i]);
            start = i + 1;
        }
        i += 1;
    }
    out.push(&code[start..]);
    if out.is_empty() {
        vec![code]
    } else {
        out
    }
}

fn strip_condition_and_color_tokens(section: &str) -> (String, Option<RgbColor>) {
    let mut out = String::with_capacity(section.len());
    let mut color = None;
    let chars: Vec<char> = section.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        let ch = chars[i];
        if ch == '"' {
            out.push(ch);
            i += 1;
            while i < chars.len() {
                out.push(chars[i]);
                if chars[i] == '"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            continue;
        }
        if ch == '\\' && i + 1 < chars.len() {
            out.push(ch);
            out.push(chars[i + 1]);
            i += 2;
            continue;
        }
        if ch == '_' && i + 1 < chars.len() {
            i += 2;
            continue;
        }
        if ch == '*' && i + 1 < chars.len() {
            i += 2;
            continue;
        }
        if ch == '[' {
            let mut end = i + 1;
            while end < chars.len() && chars[end] != ']' {
                end += 1;
            }
            if end < chars.len() {
                let token: String = chars[i + 1..end].iter().collect();
                let t_low = token.trim().to_ascii_lowercase();
                if let Some(currency_sym) = token.strip_prefix('$') {
                    let sym = currency_sym.split('-').next().unwrap_or("");
                    if !sym.is_empty() {
                        out.push('"');
                        out.push_str(sym);
                        out.push('"');
                    }
                } else {
                    match t_low.as_str() {
                        "red" => color = Some(RgbColor { r: 255, g: 0, b: 0 }),
                        "blue" => color = Some(RgbColor { r: 0, g: 0, b: 255 }),
                        "green" => color = Some(RgbColor { r: 0, g: 128, b: 0 }),
                        "yellow" => {
                            color = Some(RgbColor {
                                r: 255,
                                g: 255,
                                b: 0,
                            })
                        }
                        "magenta" => {
                            color = Some(RgbColor {
                                r: 255,
                                g: 0,
                                b: 255,
                            })
                        }
                        "cyan" => {
                            color = Some(RgbColor {
                                r: 0,
                                g: 255,
                                b: 255,
                            })
                        }
                        "black" => color = Some(RgbColor::BLACK),
                        "white" => color = Some(RgbColor::WHITE),
                        _ => {}
                    }
                }
                i = end + 1;
                continue;
            }
        }
        out.push(ch);
        i += 1;
    }
    (out, color)
}

fn detect_date_tokens(clean: &str) -> SectionDateKind {
    let mut unquoted = String::new();
    let chars: Vec<char> = clean.chars().collect();
    let mut i = 0usize;
    let mut in_q = false;
    while i < chars.len() {
        if chars[i] == '\\' && i + 1 < chars.len() {
            i += 2;
            continue;
        }
        if chars[i] == '"' {
            in_q = !in_q;
            i += 1;
            continue;
        }
        if !in_q {
            unquoted.push(chars[i].to_ascii_lowercase());
        }
        i += 1;
    }
    let has_num_ph = unquoted.contains('0') || unquoted.contains('#') || unquoted.contains('?');
    if has_num_ph {
        return SectionDateKind::None;
    }
    if unquoted.contains('y')
        || unquoted.contains('d')
        || unquoted.contains('m')
        || unquoted.contains('h')
    {
        SectionDateKind::DateTime
    } else {
        SectionDateKind::None
    }
}

pub fn excel_serial_to_ymd_hms(serial: f64) -> (i32, u32, u32, u32, u32, u32) {
    let days_whole = serial.floor().max(1.0) as i64;
    let frac = (serial - serial.floor()).clamp(0.0, 0.999999);
    let total_secs = (frac * 86_400.0).round() as u32;
    let hh = (total_secs / 3600) % 24;
    let mm = (total_secs % 3600) / 60;
    let ss = total_secs % 60;

    let adj_days = if days_whole > 60 {
        days_whole - 2
    } else {
        days_whole - 1
    };
    let z = adj_days + 693_960 + 719_468 - 719_162;
    let _ = z;

    let jdn = adj_days + 2_415_021;
    let a = jdn + 32_044;
    let b = (4 * a + 3) / 146_097;
    let c = a - (146_097 * b) / 4;
    let d = (4 * c + 3) / 1_461;
    let e = c - (1_461 * d) / 4;
    let m = (5 * e + 2) / 153;

    let day = (e - (153 * m + 2) / 5 + 1) as u32;
    let month = (m + 3 - 12 * (m / 10)) as u32;
    let year = (100 * b + d - 4800 + (m / 10)) as i32;
    (year, month.clamp(1, 12), day.clamp(1, 31), hh, mm, ss)
}

fn format_excel_serial_date(serial: f64, pat: &str) -> String {
    let (year, month, day, hh, mm, ss) = excel_serial_to_ymd_hms(serial);
    const MON_SHORT: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    const MON_LONG: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];

    let has_ampm = pat.to_ascii_lowercase().contains("am/pm");
    let chars: Vec<char> = pat.chars().collect();
    let mut out = String::new();
    let mut i = 0usize;
    let mut prev_was_hour = false;

    while i < chars.len() {
        let ch = chars[i];
        if ch == '"' {
            i += 1;
            while i < chars.len() && chars[i] != '"' {
                out.push(chars[i]);
                i += 1;
            }
            i += 1;
            continue;
        }
        if ch == '\\' && i + 1 < chars.len() {
            out.push(chars[i + 1]);
            i += 2;
            continue;
        }
        let low = ch.to_ascii_lowercase();
        if low == 'a' && i + 5 <= chars.len() {
            let sub: String = chars[i..i + 5].iter().collect();
            if sub.eq_ignore_ascii_case("am/pm") {
                out.push_str(if hh < 12 { "AM" } else { "PM" });
                i += 5;
                prev_was_hour = false;
                continue;
            }
        }
        if matches!(low, 'y' | 'm' | 'd' | 'h' | 's') {
            let mut run = 1usize;
            while i + run < chars.len() && chars[i + run].to_ascii_lowercase() == low {
                run += 1;
            }
            match low {
                'y' => {
                    if run >= 3 {
                        out.push_str(&format!("{:04}", year));
                    } else {
                        out.push_str(&format!("{:02}", year.rem_euclid(100)));
                    }
                    prev_was_hour = false;
                }
                'm' => {
                    let next_is_s = chars
                        .get(i + run..)
                        .map(|sl| sl.iter().any(|&c| c.to_ascii_lowercase() == 's'))
                        .unwrap_or(false);
                    if prev_was_hour || next_is_s {
                        if run >= 2 {
                            out.push_str(&format!("{:02}", mm));
                        } else {
                            out.push_str(&format!("{}", mm));
                        }
                    } else if run >= 4 {
                        out.push_str(MON_LONG[(month - 1) as usize]);
                    } else if run == 3 {
                        out.push_str(MON_SHORT[(month - 1) as usize]);
                    } else if run == 2 {
                        out.push_str(&format!("{:02}", month));
                    } else {
                        out.push_str(&format!("{}", month));
                    }
                    prev_was_hour = false;
                }
                'd' => {
                    if run >= 2 {
                        out.push_str(&format!("{:02}", day));
                    } else {
                        out.push_str(&format!("{}", day));
                    }
                    prev_was_hour = false;
                }
                'h' => {
                    let disp_h = if has_ampm {
                        let h12 = hh % 12;
                        if h12 == 0 {
                            12
                        } else {
                            h12
                        }
                    } else {
                        hh
                    };
                    if run >= 2 {
                        out.push_str(&format!("{:02}", disp_h));
                    } else {
                        out.push_str(&format!("{}", disp_h));
                    }
                    prev_was_hour = true;
                }
                's' => {
                    if run >= 2 {
                        out.push_str(&format!("{:02}", ss));
                    } else {
                        out.push_str(&format!("{}", ss));
                    }
                    prev_was_hour = false;
                }
                _ => {}
            }
            i += run;
            continue;
        }
        out.push(ch);
        i += 1;
    }
    out
}

fn format_numeric_section(raw_val: f64, clean: &str, auto_minus: bool) -> String {
    let mut prefix = String::new();
    let mut suffix = String::new();
    let mut num_core = String::new();
    let mut seen_ph = false;
    let mut after_core = false;

    let chars: Vec<char> = clean.chars().collect();
    let mut i = 0usize;
    let mut has_percent = false;

    while i < chars.len() {
        let ch = chars[i];
        if ch == '"' {
            i += 1;
            let mut lit = String::new();
            while i < chars.len() && chars[i] != '"' {
                lit.push(chars[i]);
                i += 1;
            }
            i += 1;
            if seen_ph {
                after_core = true;
                suffix.push_str(&lit);
            } else {
                prefix.push_str(&lit);
            }
            continue;
        }
        if ch == '\\' && i + 1 < chars.len() {
            if seen_ph {
                after_core = true;
                suffix.push(chars[i + 1]);
            } else {
                prefix.push(chars[i + 1]);
            }
            i += 2;
            continue;
        }
        if matches!(ch, '0' | '#' | '?' | '.' | ',' | 'E' | 'e' | '+') && !after_core {
            if matches!(ch, '0' | '#' | '?') {
                seen_ph = true;
            }
            if seen_ph || ch == '.' {
                num_core.push(ch);
                i += 1;
                continue;
            }
        }
        if ch == '%' {
            has_percent = true;
        }
        if seen_ph {
            after_core = true;
            suffix.push(ch);
        } else {
            prefix.push(ch);
        }
        i += 1;
    }

    if !seen_ph {
        return format!("{}{}", prefix, suffix);
    }

    let mut v = raw_val.abs();
    if has_percent {
        v *= 100.0;
    }

    if let Some(e_pos) = num_core.find('E').or_else(|| num_core.find('e')) {
        let dec_part = &num_core[..e_pos];
        let decimals = dec_part
            .split('.')
            .nth(1)
            .map(|d| d.chars().filter(|&c| matches!(c, '0' | '#')).count())
            .unwrap_or(2);
        let exp = if v == 0.0 {
            0i32
        } else {
            v.log10().floor() as i32
        };
        let mant = if v == 0.0 { 0.0 } else { v / 10.0f64.powi(exp) };
        let sign = if auto_minus && raw_val < 0.0 { "-" } else { "" };
        let e_sign = if exp >= 0 { "+" } else { "-" };
        return format!(
            "{}{}{:.*}{}E{}{:02}{}",
            sign,
            prefix,
            decimals,
            mant,
            "",
            e_sign,
            exp.abs(),
            suffix
        );
    }

    let mut trimmed_core = num_core.as_str();
    let mut trailing_commas = 0usize;
    while let Some(stripped) = trimmed_core.strip_suffix(',') {
        trailing_commas += 1;
        trimmed_core = stripped;
    }
    for _ in 0..trailing_commas {
        v /= 1000.0;
    }

    let use_thousands = trimmed_core.contains(',');
    let (int_pat, dec_pat) = match trimmed_core.split_once('.') {
        Some((ip, dp)) => (ip, dp),
        None => (trimmed_core, ""),
    };

    let min_int_digits = int_pat.chars().filter(|&c| c == '0').count();
    let max_dec_digits = dec_pat
        .chars()
        .filter(|&c| matches!(c, '0' | '#' | '?'))
        .count();
    let min_dec_digits = dec_pat.chars().filter(|&c| c == '0').count();

    let scale = 10.0f64.powi(max_dec_digits as i32);
    let rounded = (v * scale).round() / scale;
    let formatted_fixed = format!("{:.*}", max_dec_digits, rounded);
    let (raw_int_str, raw_dec_str) = match formatted_fixed.split_once('.') {
        Some((is, ds)) => (is, ds),
        None => (formatted_fixed.as_str(), ""),
    };

    let mut int_str = if raw_int_str == "0" && min_int_digits == 0 {
        String::new()
    } else if raw_int_str.len() < min_int_digits {
        format!("{:0>width$}", raw_int_str, width = min_int_digits)
    } else {
        raw_int_str.to_string()
    };

    if use_thousands && int_str.len() > 3 {
        let mut grouped = String::with_capacity(int_str.len() + int_str.len() / 3);
        let len = int_str.len();
        for (idx, ch) in int_str.chars().enumerate() {
            if idx > 0 && (len - idx) % 3 == 0 {
                grouped.push(',');
            }
            grouped.push(ch);
        }
        int_str = grouped;
    }

    let mut dec_trimmed = raw_dec_str.to_string();
    while dec_trimmed.len() > min_dec_digits && dec_trimmed.ends_with('0') {
        dec_trimmed.pop();
    }

    let sign_prefix = if auto_minus && raw_val < 0.0 && rounded > 0.0 {
        "-"
    } else {
        ""
    };

    let number_body = if dec_trimmed.is_empty() {
        if int_str.is_empty() {
            "0".to_string()
        } else {
            int_str
        }
    } else {
        format!("{}.{}", int_str, dec_trimmed)
    };

    format!("{}{}{}{}", sign_prefix, prefix, number_body, suffix)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excel_numfmt_covers_thousands_currency_percent_negative_sections_and_dates() {
        assert_eq!(
            NumFmtFormatter::format_value(1234567.89, Some("$#,##0.0"), false).text,
            "$1,234,567.9"
        );
        assert_eq!(
            NumFmtFormatter::format_value(-4250.0, Some("#,##0;[Red](#,##0);\"-\""), false),
            FormattedNumber {
                text: "(4,250)".to_string(),
                override_color: Some(RgbColor { r: 255, g: 0, b: 0 }),
            }
        );
        assert_eq!(
            NumFmtFormatter::format_value(0.0, Some("#,##0;(#,##0);\"-\""), false).text,
            "-"
        );
        assert_eq!(
            NumFmtFormatter::format_value(0.184, Some("0.0%"), false).text,
            "18.4%"
        );
        assert_eq!(
            NumFmtFormatter::format_value(2_500_000.0, Some("$#,##0,,\"M\""), false).text,
            "$3M"
        );
        assert_eq!(
            NumFmtFormatter::format_value(45658.0, Some("yyyy-mm-dd"), false).text,
            "2025-01-01"
        );
    }
}
