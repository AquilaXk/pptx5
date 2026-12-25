//! Pure-Rust Embedded Chart Worksheet Formula Evaluator (`pptx5-model`):
//! Evaluates Excel-compatible arithmetic expressions, A1 cell/range references (`B2:D10`),
//! and statistical/math chart formulas (`SUM`, `AVERAGE`, `MIN`, `MAX`, `COUNT`, `MEDIAN`,
//! `STDEV`, `IF`, `ABS`, `ROUND`, `SQRT`, `POWER`, `PRODUCT`) for dynamic chart series sync.

use std::collections::BTreeMap;

/// 0-based `(row, col)` spreadsheet cell coordinate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CellCoord {
    pub row: u32,
    pub col: u32,
}

impl CellCoord {
    /// Parses an A1-style reference like `"A1"`, `"$B$12"`, `"AA3"` into 0-based `(row, col)`.
    pub fn parse_a1(s: &str) -> Option<Self> {
        let clean = s.trim();
        let mut col = 0u32;
        let mut saw_col = false;
        let mut row = 0u32;
        let mut saw_row = false;
        for ch in clean.chars() {
            if ch == '$' {
                continue;
            }
            if ch.is_ascii_alphabetic() {
                if saw_row {
                    return None;
                }
                let v = (ch.to_ascii_uppercase() as u32) - ('A' as u32) + 1;
                col = col.checked_mul(26)?.checked_add(v)?;
                saw_col = true;
            } else if ch.is_ascii_digit() {
                if !saw_col {
                    return None;
                }
                row = row
                    .checked_mul(10)?
                    .checked_add((ch as u32) - ('0' as u32))?;
                saw_row = true;
            } else {
                return None;
            }
        }
        if !saw_col || !saw_row || row == 0 || col == 0 {
            return None;
        }
        Some(Self {
            row: row - 1,
            col: col - 1,
        })
    }

    pub fn format_a1(self) -> String {
        let mut c = self.col + 1;
        let mut letters = Vec::new();
        while c > 0 {
            c -= 1;
            letters.push((b'A' + (c % 26) as u8) as char);
            c /= 26;
        }
        letters.reverse();
        let col_str: String = letters.into_iter().collect();
        format!("{}{}", col_str, self.row + 1)
    }
}

/// Rectangular A1 cell range (`start..=end`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellRange {
    pub start: CellCoord,
    pub end: CellCoord,
}

impl CellRange {
    pub fn parse(s: &str) -> Option<Self> {
        let stripped = match s.rfind('!') {
            Some(pos) => &s[pos + 1..],
            None => s,
        };
        if let Some((a, b)) = stripped.split_once(':') {
            let ca = CellCoord::parse_a1(a)?;
            let cb = CellCoord::parse_a1(b)?;
            Some(Self {
                start: CellCoord {
                    row: ca.row.min(cb.row),
                    col: ca.col.min(cb.col),
                },
                end: CellCoord {
                    row: ca.row.max(cb.row),
                    col: ca.col.max(cb.col),
                },
            })
        } else {
            let c = CellCoord::parse_a1(stripped)?;
            Some(Self { start: c, end: c })
        }
    }

    pub fn iter_coords(&self) -> Vec<CellCoord> {
        let rows = (self.end.row - self.start.row + 1).min(4096);
        let cols = (self.end.col - self.start.col + 1).min(256);
        let mut out = Vec::with_capacity((rows * cols) as usize);
        for r in self.start.row..(self.start.row + rows) {
            for c in self.start.col..(self.start.col + cols) {
                out.push(CellCoord { row: r, col: c });
            }
        }
        out
    }
}

/// Lightweight sparse numeric grid backing embedded chart worksheet evaluation.
#[derive(Debug, Clone, Default)]
pub struct ChartSheetGrid {
    cells: BTreeMap<CellCoord, f64>,
}

impl ChartSheetGrid {
    pub fn set(&mut self, a1: &str, value: f64) -> bool {
        if let Some(coord) = CellCoord::parse_a1(a1) {
            self.cells.insert(coord, value);
            true
        } else {
            false
        }
    }

    pub fn get_coord(&self, coord: CellCoord) -> Option<f64> {
        self.cells.get(&coord).copied()
    }

    pub fn collect_range(&self, range: CellRange) -> Vec<f64> {
        range
            .iter_coords()
            .into_iter()
            .filter_map(|c| self.get_coord(c))
            .collect()
    }

    /// Evaluates an Excel-style numeric formula string (with or without leading `=`).
    pub fn eval_formula(&self, formula: &str) -> Result<f64, &'static str> {
        let trimmed = formula.trim();
        let body = trimmed.strip_prefix('=').unwrap_or(trimmed).trim();
        if body.is_empty() {
            return Err("empty formula");
        }
        let tokens = tokenize_formula(body)?;
        let mut parser = FormulaParser {
            tokens: &tokens,
            pos: 0,
            grid: self,
            depth: 0,
        };
        let val = parser.parse_comparison()?;
        if parser.pos < parser.tokens.len() {
            return Err("unexpected trailing formula token");
        }
        if !val.is_finite() {
            return Err("non-finite formula result");
        }
        Ok(val)
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(f64),
    Ident(String),
    Range(CellRange),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    LParen,
    RParen,
    Comma,
    Eq,
    Neq,
    Lt,
    Le,
    Gt,
    Ge,
}

fn tokenize_formula(src: &str) -> Result<Vec<Tok>, &'static str> {
    let bytes = src.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut out = Vec::new();
    while i < len {
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        match b {
            b'+' => {
                out.push(Tok::Plus);
                i += 1;
            }
            b'-' => {
                out.push(Tok::Minus);
                i += 1;
            }
            b'*' => {
                out.push(Tok::Star);
                i += 1;
            }
            b'/' => {
                out.push(Tok::Slash);
                i += 1;
            }
            b'^' => {
                out.push(Tok::Caret);
                i += 1;
            }
            b'(' => {
                out.push(Tok::LParen);
                i += 1;
            }
            b')' => {
                out.push(Tok::RParen);
                i += 1;
            }
            b',' => {
                out.push(Tok::Comma);
                i += 1;
            }
            b'=' => {
                out.push(Tok::Eq);
                i += 1;
            }
            b'<' => {
                if i + 1 < len && bytes[i + 1] == b'=' {
                    out.push(Tok::Le);
                    i += 2;
                } else if i + 1 < len && bytes[i + 1] == b'>' {
                    out.push(Tok::Neq);
                    i += 2;
                } else {
                    out.push(Tok::Lt);
                    i += 1;
                }
            }
            b'>' => {
                if i + 1 < len && bytes[i + 1] == b'=' {
                    out.push(Tok::Ge);
                    i += 2;
                } else {
                    out.push(Tok::Gt);
                    i += 1;
                }
            }
            b'0'..=b'9' | b'.' => {
                let start = i;
                while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                    i += 1;
                }
                if i < len && (bytes[i] == b'e' || bytes[i] == b'E') {
                    i += 1;
                    if i < len && (bytes[i] == b'+' || bytes[i] == b'-') {
                        i += 1;
                    }
                    while i < len && bytes[i].is_ascii_digit() {
                        i += 1;
                    }
                }
                let s = &src[start..i];
                let num = s.parse::<f64>().map_err(|_| "invalid numeric literal")?;
                out.push(Tok::Num(num));
            }
            b'A'..=b'Z' | b'a'..=b'z' | b'$' | b'_' => {
                let start = i;
                while i < len
                    && (bytes[i].is_ascii_alphanumeric()
                        || matches!(bytes[i], b'$' | b':' | b'_' | b'.' | b'!'))
                {
                    i += 1;
                }
                let raw = &src[start..i];
                if raw.contains(':') {
                    let rng = CellRange::parse(raw).ok_or("invalid cell range")?;
                    out.push(Tok::Range(rng));
                } else {
                    out.push(Tok::Ident(raw.to_string()));
                }
            }
            _ => return Err("unsupported character in formula"),
        }
    }
    Ok(out)
}

struct FormulaParser<'a> {
    tokens: &'a [Tok],
    pos: usize,
    grid: &'a ChartSheetGrid,
    depth: usize,
}

impl<'a> FormulaParser<'a> {
    const MAX_DEPTH: usize = 64;

    fn peek(&self) -> Option<&Tok> {
        self.tokens.get(self.pos)
    }

    fn parse_comparison(&mut self) -> Result<f64, &'static str> {
        let mut lhs = self.parse_additive()?;
        while let Some(op) = self.peek().cloned() {
            let cmp = match op {
                Tok::Eq | Tok::Neq | Tok::Lt | Tok::Le | Tok::Gt | Tok::Ge => {
                    self.pos += 1;
                    let rhs = self.parse_additive()?;
                    match op {
                        Tok::Eq => (lhs - rhs).abs() < 1e-12,
                        Tok::Neq => (lhs - rhs).abs() >= 1e-12,
                        Tok::Lt => lhs < rhs,
                        Tok::Le => lhs <= rhs,
                        Tok::Gt => lhs > rhs,
                        Tok::Ge => lhs >= rhs,
                        _ => false,
                    }
                }
                _ => break,
            };
            lhs = if cmp { 1.0 } else { 0.0 };
        }
        Ok(lhs)
    }

    fn parse_additive(&mut self) -> Result<f64, &'static str> {
        let mut lhs = self.parse_multiplicative()?;
        while let Some(op) = self.peek().cloned() {
            match op {
                Tok::Plus => {
                    self.pos += 1;
                    lhs += self.parse_multiplicative()?;
                }
                Tok::Minus => {
                    self.pos += 1;
                    lhs -= self.parse_multiplicative()?;
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_multiplicative(&mut self) -> Result<f64, &'static str> {
        let mut lhs = self.parse_power()?;
        while let Some(op) = self.peek().cloned() {
            match op {
                Tok::Star => {
                    self.pos += 1;
                    lhs *= self.parse_power()?;
                }
                Tok::Slash => {
                    self.pos += 1;
                    let rhs = self.parse_power()?;
                    if rhs.abs() < 1e-15 {
                        return Err("division by zero");
                    }
                    lhs /= rhs;
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_power(&mut self) -> Result<f64, &'static str> {
        let base = self.parse_unary()?;
        if matches!(self.peek(), Some(Tok::Caret)) {
            self.pos += 1;
            let exp = self.parse_power()?;
            Ok(base.powf(exp))
        } else {
            Ok(base)
        }
    }

    fn parse_unary(&mut self) -> Result<f64, &'static str> {
        match self.peek() {
            Some(Tok::Plus) => {
                self.pos += 1;
                self.parse_unary()
            }
            Some(Tok::Minus) => {
                self.pos += 1;
                Ok(-self.parse_unary()?)
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Result<f64, &'static str> {
        if self.depth >= Self::MAX_DEPTH {
            return Err("formula recursion depth exceeded");
        }
        self.depth += 1;
        let res = match self.peek().cloned() {
            Some(Tok::Num(n)) => {
                self.pos += 1;
                Ok(n)
            }
            Some(Tok::LParen) => {
                self.pos += 1;
                let v = self.parse_comparison()?;
                if !matches!(self.peek(), Some(Tok::RParen)) {
                    Err("missing closing parenthesis")
                } else {
                    self.pos += 1;
                    Ok(v)
                }
            }
            Some(Tok::Ident(name)) => {
                self.pos += 1;
                if matches!(self.peek(), Some(Tok::LParen)) {
                    self.parse_function_call(&name)
                } else {
                    let coord = CellCoord::parse_a1(&name).ok_or("unknown identifier")?;
                    Ok(self.grid.get_coord(coord).unwrap_or(0.0))
                }
            }
            _ => Err("expected primary expression"),
        };
        self.depth -= 1;
        res
    }

    fn parse_function_call(&mut self, name: &str) -> Result<f64, &'static str> {
        self.pos += 1; // consume '('
        let mut flat_args: Vec<f64> = Vec::new();
        let mut scalar_args: Vec<f64> = Vec::new();

        if !matches!(self.peek(), Some(Tok::RParen)) {
            loop {
                if let Some(Tok::Range(rng)) = self.peek().cloned() {
                    self.pos += 1;
                    let vals = self.grid.collect_range(rng);
                    flat_args.extend_from_slice(&vals);
                } else {
                    let v = self.parse_comparison()?;
                    flat_args.push(v);
                    scalar_args.push(v);
                }
                if matches!(self.peek(), Some(Tok::Comma)) {
                    self.pos += 1;
                } else {
                    break;
                }
            }
        }
        if !matches!(self.peek(), Some(Tok::RParen)) {
            return Err("missing closing ')' in function call");
        }
        self.pos += 1;

        let upper = name.to_ascii_uppercase();
        match upper.as_str() {
            "SUM" => Ok(flat_args.iter().sum()),
            "PRODUCT" => Ok(flat_args.iter().product()),
            "COUNT" => Ok(flat_args.len() as f64),
            "AVERAGE" | "AVG" => {
                if flat_args.is_empty() {
                    Err("AVERAGE of empty range")
                } else {
                    Ok(flat_args.iter().sum::<f64>() / (flat_args.len() as f64))
                }
            }
            "MIN" => flat_args
                .iter()
                .copied()
                .reduce(f64::min)
                .ok_or("MIN of empty range"),
            "MAX" => flat_args
                .iter()
                .copied()
                .reduce(f64::max)
                .ok_or("MAX of empty range"),
            "MEDIAN" => {
                if flat_args.is_empty() {
                    return Err("MEDIAN of empty range");
                }
                flat_args.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                let mid = flat_args.len() / 2;
                if flat_args.len() % 2 == 1 {
                    Ok(flat_args[mid])
                } else {
                    Ok(0.5 * (flat_args[mid - 1] + flat_args[mid]))
                }
            }
            "STDEV" | "STDEV.S" => {
                if flat_args.len() < 2 {
                    return Err("STDEV requires >= 2 samples");
                }
                let mean = flat_args.iter().sum::<f64>() / (flat_args.len() as f64);
                let var = flat_args
                    .iter()
                    .map(|&v| (v - mean) * (v - mean))
                    .sum::<f64>()
                    / ((flat_args.len() - 1) as f64);
                Ok(var.sqrt())
            }
            "ABS" => Ok(scalar_args
                .first()
                .copied()
                .ok_or("ABS requires 1 arg")?
                .abs()),
            "SQRT" => {
                let x = scalar_args.first().copied().ok_or("SQRT requires 1 arg")?;
                if x < 0.0 {
                    Err("SQRT of negative number")
                } else {
                    Ok(x.sqrt())
                }
            }
            "POWER" => {
                let b = scalar_args
                    .first()
                    .copied()
                    .ok_or("POWER requires 2 args")?;
                let e = scalar_args.get(1).copied().ok_or("POWER requires 2 args")?;
                Ok(b.powf(e))
            }
            "ROUND" => {
                let v = scalar_args
                    .first()
                    .copied()
                    .ok_or("ROUND requires 2 args")?;
                let digits = scalar_args
                    .get(1)
                    .copied()
                    .unwrap_or(0.0)
                    .clamp(-10.0, 10.0);
                let factor = 10.0f64.powf(digits);
                Ok((v * factor).round() / factor)
            }
            "IF" => {
                let cond = scalar_args.first().copied().ok_or("IF requires 3 args")?;
                let t_val = scalar_args.get(1).copied().unwrap_or(1.0);
                let f_val = scalar_args.get(2).copied().unwrap_or(0.0);
                Ok(if cond.abs() > 1e-12 { t_val } else { f_val })
            }
            _ => Err("unsupported chart worksheet function"),
        }
    }
}
