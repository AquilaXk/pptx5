use crate::{Emu, EngineError, PartTransaction, PresentationSession, RgbColor, UndoEntry};
use pptx5_xml::{
    canonicalize_ooxml_element, parse_xml, serialize_xml, XmlDocument, XmlElement, XmlNode,
};
use std::collections::HashMap;
use std::f64::consts::{E, PI};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SmilShapeVars {
    pub ppt_x: f64,
    pub ppt_y: f64,
    pub ppt_w: f64,
    pub ppt_h: f64,
    pub base_val: f64,
    pub progress: f64,
}

impl Default for SmilShapeVars {
    fn default() -> Self {
        Self {
            ppt_x: 0.5,
            ppt_y: 0.5,
            ppt_w: 0.25,
            ppt_h: 0.20,
            base_val: 0.0,
            progress: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum ExprTok {
    Num(f64),
    Ident(String),
    Dollar,
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    LParen,
    RParen,
    Comma,
    Question,
    Colon,
    Lt,
    Le,
    Gt,
    Ge,
    EqEq,
    NotEq,
}

pub struct SmilFormulaEvaluator;

impl SmilFormulaEvaluator {
    pub fn eval(expr: &str, vars: &SmilShapeVars) -> f64 {
        let toks = tokenize_smil_expr(expr);
        if toks.is_empty() {
            return vars.base_val;
        }
        let mut parser = SmilExprParser {
            toks: &toks,
            pos: 0,
            vars,
        };
        let v = parser.parse_ternary();
        if v.is_finite() {
            v
        } else {
            vars.base_val
        }
    }
}

fn tokenize_smil_expr(src: &str) -> Vec<ExprTok> {
    let mut out = Vec::new();
    let bytes = src.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if b.is_ascii_digit() || (b == b'.' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_digit())
        {
            let start = i;
            i += 1;
            while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                i += 1;
            }
            if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
                i += 1;
                if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
                    i += 1;
                }
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
            }
            if let Ok(num) = src[start..i].parse::<f64>() {
                out.push(ExprTok::Num(num));
            }
            continue;
        }
        if b == b'#' || b.is_ascii_alphabetic() || b == b'_' {
            let start = i;
            i += 1;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            out.push(ExprTok::Ident(src[start..i].to_ascii_lowercase()));
            continue;
        }
        match b {
            b'$' => {
                out.push(ExprTok::Dollar);
                i += 1;
            }
            b'+' => {
                out.push(ExprTok::Plus);
                i += 1;
            }
            b'-' => {
                out.push(ExprTok::Minus);
                i += 1;
            }
            b'*' => {
                out.push(ExprTok::Star);
                i += 1;
            }
            b'/' => {
                out.push(ExprTok::Slash);
                i += 1;
            }
            b'^' => {
                out.push(ExprTok::Caret);
                i += 1;
            }
            b'(' => {
                out.push(ExprTok::LParen);
                i += 1;
            }
            b')' => {
                out.push(ExprTok::RParen);
                i += 1;
            }
            b',' => {
                out.push(ExprTok::Comma);
                i += 1;
            }
            b'?' => {
                out.push(ExprTok::Question);
                i += 1;
            }
            b':' => {
                out.push(ExprTok::Colon);
                i += 1;
            }
            b'<' => {
                if i + 1 < bytes.len() && bytes[i + 1] == b'=' {
                    out.push(ExprTok::Le);
                    i += 2;
                } else {
                    out.push(ExprTok::Lt);
                    i += 1;
                }
            }
            b'>' => {
                if i + 1 < bytes.len() && bytes[i + 1] == b'=' {
                    out.push(ExprTok::Ge);
                    i += 2;
                } else {
                    out.push(ExprTok::Gt);
                    i += 1;
                }
            }
            b'=' => {
                if i + 1 < bytes.len() && bytes[i + 1] == b'=' {
                    i += 2;
                } else {
                    i += 1;
                }
                out.push(ExprTok::EqEq);
            }
            b'!' if i + 1 < bytes.len() && bytes[i + 1] == b'=' => {
                out.push(ExprTok::NotEq);
                i += 2;
            }
            _ => {
                i += 1;
            }
        }
    }
    out
}

struct SmilExprParser<'a> {
    toks: &'a [ExprTok],
    pos: usize,
    vars: &'a SmilShapeVars,
}

impl<'a> SmilExprParser<'a> {
    fn peek(&self) -> Option<&'a ExprTok> {
        self.toks.get(self.pos)
    }

    fn parse_ternary(&mut self) -> f64 {
        let cond = self.parse_comparison();
        if self.peek() == Some(&ExprTok::Question) {
            self.pos += 1;
            let on_true = self.parse_ternary();
            if self.peek() == Some(&ExprTok::Colon) {
                self.pos += 1;
            }
            let on_false = self.parse_ternary();
            if cond.abs() > 1e-12 {
                on_true
            } else {
                on_false
            }
        } else {
            cond
        }
    }

    fn parse_comparison(&mut self) -> f64 {
        let mut lhs = self.parse_additive();
        while let Some(op) = self.peek() {
            let cmp = match op {
                ExprTok::Lt => 1,
                ExprTok::Le => 2,
                ExprTok::Gt => 3,
                ExprTok::Ge => 4,
                ExprTok::EqEq => 5,
                ExprTok::NotEq => 6,
                _ => break,
            };
            self.pos += 1;
            let rhs = self.parse_additive();
            let truth = match cmp {
                1 => lhs < rhs,
                2 => lhs <= rhs,
                3 => lhs > rhs,
                4 => lhs >= rhs,
                5 => (lhs - rhs).abs() <= 1e-9,
                _ => (lhs - rhs).abs() > 1e-9,
            };
            lhs = if truth { 1.0 } else { 0.0 };
        }
        lhs
    }

    fn parse_additive(&mut self) -> f64 {
        let mut acc = self.parse_multiplicative();
        while let Some(op) = self.peek() {
            match op {
                ExprTok::Plus => {
                    self.pos += 1;
                    acc += self.parse_multiplicative();
                }
                ExprTok::Minus => {
                    self.pos += 1;
                    acc -= self.parse_multiplicative();
                }
                _ => break,
            }
        }
        acc
    }

    fn parse_multiplicative(&mut self) -> f64 {
        let mut acc = self.parse_power();
        while let Some(op) = self.peek() {
            match op {
                ExprTok::Star => {
                    self.pos += 1;
                    acc *= self.parse_power();
                }
                ExprTok::Slash => {
                    self.pos += 1;
                    let d = self.parse_power();
                    acc = if d.abs() < 1e-12 { 0.0 } else { acc / d };
                }
                _ => break,
            }
        }
        acc
    }

    fn parse_power(&mut self) -> f64 {
        let base = self.parse_unary();
        if self.peek() == Some(&ExprTok::Caret) {
            self.pos += 1;
            let exp = self.parse_power();
            base.powf(exp)
        } else {
            base
        }
    }

    fn parse_unary(&mut self) -> f64 {
        match self.peek() {
            Some(ExprTok::Minus) => {
                self.pos += 1;
                -self.parse_unary()
            }
            Some(ExprTok::Plus) => {
                self.pos += 1;
                self.parse_unary()
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> f64 {
        match self.peek() {
            Some(ExprTok::Num(v)) => {
                self.pos += 1;
                *v
            }
            Some(ExprTok::Dollar) => {
                self.pos += 1;
                self.vars.base_val
            }
            Some(ExprTok::LParen) => {
                self.pos += 1;
                let inner = self.parse_ternary();
                if self.peek() == Some(&ExprTok::RParen) {
                    self.pos += 1;
                }
                inner
            }
            Some(ExprTok::Ident(name)) => {
                let ident = name.clone();
                self.pos += 1;
                if self.peek() == Some(&ExprTok::LParen) {
                    self.pos += 1;
                    let mut args = Vec::new();
                    if self.peek() != Some(&ExprTok::RParen) {
                        loop {
                            args.push(self.parse_ternary());
                            if self.peek() == Some(&ExprTok::Comma) {
                                self.pos += 1;
                            } else {
                                break;
                            }
                        }
                    }
                    if self.peek() == Some(&ExprTok::RParen) {
                        self.pos += 1;
                    }
                    eval_smil_fn(&ident, &args, self.vars)
                } else {
                    match ident.as_str() {
                        "#ppt_x" | "ppt_x" => self.vars.ppt_x,
                        "#ppt_y" | "ppt_y" => self.vars.ppt_y,
                        "#ppt_w" | "ppt_w" => self.vars.ppt_w,
                        "#ppt_h" | "ppt_h" => self.vars.ppt_h,
                        "pi" => PI,
                        "e" => E,
                        "progress" | "t" => self.vars.progress,
                        _ => 0.0,
                    }
                }
            }
            _ => 0.0,
        }
    }
}

fn eval_smil_fn(name: &str, args: &[f64], vars: &SmilShapeVars) -> f64 {
    let a0 = args.first().copied().unwrap_or(0.0);
    let a1 = args.get(1).copied().unwrap_or(0.0);
    match name {
        "sin" => a0.sin(),
        "cos" => a0.cos(),
        "tan" => a0.tan(),
        "asin" => a0.clamp(-1.0, 1.0).asin(),
        "acos" => a0.clamp(-1.0, 1.0).acos(),
        "atan" => a0.atan(),
        "atan2" => a0.atan2(a1),
        "abs" => a0.abs(),
        "sqrt" => a0.max(0.0).sqrt(),
        "exp" => a0.exp(),
        "ln" | "log" => {
            if a0 > 0.0 {
                a0.ln()
            } else {
                0.0
            }
        }
        "floor" => a0.floor(),
        "ceil" => a0.ceil(),
        "round" => a0.round(),
        "min" => a0.min(a1),
        "max" => a0.max(a1),
        "deg" => a0.to_degrees(),
        "rad" => a0.to_radians(),
        "rand" => {
            let h = ((vars.ppt_x * 12.9898 + vars.ppt_y * 78.233 + a0 * 37.719).sin()
                * 43_758.545_3)
                .fract();
            h.abs()
        }
        _ => a0,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum MotionSegment {
    MoveTo(f64, f64),
    LineTo(f64, f64),
    QuadTo(f64, f64, f64, f64),
    CubicTo(f64, f64, f64, f64, f64, f64),
    Close,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CompiledMotionPath {
    pub segments: Vec<MotionSegment>,
    pub polyline: Vec<(f64, f64, f64)>,
    pub total_arc_len: f64,
    pub auto_rotate_tangent: bool,
    pub origin_angle_deg: f64,
}

impl CompiledMotionPath {
    pub fn parse_svg_motion_path(
        path_d: &str,
        auto_rotate_tangent: bool,
        origin_angle_deg: f64,
    ) -> Self {
        let mut segs = Vec::new();
        let mut cur = (0.0f64, 0.0f64);
        let mut sub_start = (0.0f64, 0.0f64);
        let mut cmd = 'M';
        let tokens = split_svg_path_tokens(path_d);
        let mut idx = 0usize;

        while idx < tokens.len() {
            if tokens[idx].len() == 1 && tokens[idx].as_bytes()[0].is_ascii_alphabetic() {
                cmd = tokens[idx].as_bytes()[0] as char;
                idx += 1;
                if cmd == 'Z' || cmd == 'z' {
                    segs.push(MotionSegment::Close);
                    cur = sub_start;
                    continue;
                }
            }
            match cmd {
                'M' | 'm' => {
                    if idx + 1 >= tokens.len() {
                        break;
                    }
                    let mut x = tokens[idx].parse::<f64>().unwrap_or(0.0);
                    let mut y = tokens[idx + 1].parse::<f64>().unwrap_or(0.0);
                    idx += 2;
                    if cmd == 'm' {
                        x += cur.0;
                        y += cur.1;
                    }
                    segs.push(MotionSegment::MoveTo(x, y));
                    cur = (x, y);
                    sub_start = cur;
                    cmd = if cmd == 'm' { 'l' } else { 'L' };
                }
                'L' | 'l' => {
                    if idx + 1 >= tokens.len() {
                        break;
                    }
                    let mut x = tokens[idx].parse::<f64>().unwrap_or(0.0);
                    let mut y = tokens[idx + 1].parse::<f64>().unwrap_or(0.0);
                    idx += 2;
                    if cmd == 'l' {
                        x += cur.0;
                        y += cur.1;
                    }
                    segs.push(MotionSegment::LineTo(x, y));
                    cur = (x, y);
                }
                'Q' | 'q' => {
                    if idx + 3 >= tokens.len() {
                        break;
                    }
                    let mut x1 = tokens[idx].parse::<f64>().unwrap_or(0.0);
                    let mut y1 = tokens[idx + 1].parse::<f64>().unwrap_or(0.0);
                    let mut x = tokens[idx + 2].parse::<f64>().unwrap_or(0.0);
                    let mut y = tokens[idx + 3].parse::<f64>().unwrap_or(0.0);
                    idx += 4;
                    if cmd == 'q' {
                        x1 += cur.0;
                        y1 += cur.1;
                        x += cur.0;
                        y += cur.1;
                    }
                    segs.push(MotionSegment::QuadTo(x1, y1, x, y));
                    cur = (x, y);
                }
                'C' | 'c' => {
                    if idx + 5 >= tokens.len() {
                        break;
                    }
                    let mut x1 = tokens[idx].parse::<f64>().unwrap_or(0.0);
                    let mut y1 = tokens[idx + 1].parse::<f64>().unwrap_or(0.0);
                    let mut x2 = tokens[idx + 2].parse::<f64>().unwrap_or(0.0);
                    let mut y2 = tokens[idx + 3].parse::<f64>().unwrap_or(0.0);
                    let mut x = tokens[idx + 4].parse::<f64>().unwrap_or(0.0);
                    let mut y = tokens[idx + 5].parse::<f64>().unwrap_or(0.0);
                    idx += 6;
                    if cmd == 'c' {
                        x1 += cur.0;
                        y1 += cur.1;
                        x2 += cur.0;
                        y2 += cur.1;
                        x += cur.0;
                        y += cur.1;
                    }
                    segs.push(MotionSegment::CubicTo(x1, y1, x2, y2, x, y));
                    cur = (x, y);
                }
                'E' | 'e' => {
                    idx += 1;
                }
                _ => {
                    idx += 1;
                }
            }
        }

        let mut poly: Vec<(f64, f64, f64)> = Vec::new();
        let mut p_cur = (0.0f64, 0.0f64);
        let mut p_start = (0.0f64, 0.0f64);
        let mut cum = 0.0f64;

        for seg in &segs {
            match *seg {
                MotionSegment::MoveTo(x, y) => {
                    p_cur = (x, y);
                    p_start = p_cur;
                    if poly.is_empty() {
                        poly.push((x, y, 0.0));
                    }
                }
                MotionSegment::LineTo(x, y) => {
                    let d = ((x - p_cur.0).powi(2) + (y - p_cur.1).powi(2)).sqrt();
                    cum += d;
                    poly.push((x, y, cum));
                    p_cur = (x, y);
                }
                MotionSegment::QuadTo(x1, y1, x2, y2) => {
                    let steps = 20usize;
                    let p0 = p_cur;
                    for s in 1..=steps {
                        let t = (s as f64) / (steps as f64);
                        let mt = 1.0 - t;
                        let px = mt * mt * p0.0 + 2.0 * mt * t * x1 + t * t * x2;
                        let py = mt * mt * p0.1 + 2.0 * mt * t * y1 + t * t * y2;
                        let d = ((px - p_cur.0).powi(2) + (py - p_cur.1).powi(2)).sqrt();
                        cum += d;
                        poly.push((px, py, cum));
                        p_cur = (px, py);
                    }
                }
                MotionSegment::CubicTo(x1, y1, x2, y2, x3, y3) => {
                    let steps = 24usize;
                    let p0 = p_cur;
                    for s in 1..=steps {
                        let t = (s as f64) / (steps as f64);
                        let mt = 1.0 - t;
                        let px = mt.powi(3) * p0.0
                            + 3.0 * mt.powi(2) * t * x1
                            + 3.0 * mt * t.powi(2) * x2
                            + t.powi(3) * x3;
                        let py = mt.powi(3) * p0.1
                            + 3.0 * mt.powi(2) * t * y1
                            + 3.0 * mt * t.powi(2) * y2
                            + t.powi(3) * y3;
                        let d = ((px - p_cur.0).powi(2) + (py - p_cur.1).powi(2)).sqrt();
                        cum += d;
                        poly.push((px, py, cum));
                        p_cur = (px, py);
                    }
                }
                MotionSegment::Close => {
                    let d = ((p_start.0 - p_cur.0).powi(2) + (p_start.1 - p_cur.1).powi(2)).sqrt();
                    if d > 1e-9 {
                        cum += d;
                        poly.push((p_start.0, p_start.1, cum));
                    }
                    p_cur = p_start;
                }
            }
        }
        if poly.is_empty() {
            poly.push((0.0, 0.0, 0.0));
        }

        Self {
            segments: segs,
            polyline: poly,
            total_arc_len: cum,
            auto_rotate_tangent,
            origin_angle_deg,
        }
    }

    pub fn sample_at(&self, progress: f64) -> (f64, f64, f64) {
        if self.polyline.len() <= 1 || self.total_arc_len <= 1e-12 {
            let p = self.polyline.first().copied().unwrap_or((0.0, 0.0, 0.0));
            return (p.0, p.1, self.origin_angle_deg);
        }
        let target_s = progress.clamp(0.0, 1.0) * self.total_arc_len;
        let mut hi = 1usize;
        while hi + 1 < self.polyline.len() && self.polyline[hi].2 < target_s {
            hi += 1;
        }
        let p0 = self.polyline[hi - 1];
        let p1 = self.polyline[hi];
        let seg_len = (p1.2 - p0.2).max(1e-12);
        let frac = ((target_s - p0.2) / seg_len).clamp(0.0, 1.0);
        let x = p0.0 + (p1.0 - p0.0) * frac;
        let y = p0.1 + (p1.1 - p0.1) * frac;
        let rot = if self.auto_rotate_tangent {
            self.origin_angle_deg + (p1.1 - p0.1).atan2(p1.0 - p0.0).to_degrees()
        } else {
            self.origin_angle_deg
        };
        (x, y, rot)
    }
}

fn split_svg_path_tokens(d: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = d.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() || b == b',' {
            i += 1;
            continue;
        }
        if b.is_ascii_alphabetic() {
            out.push((b as char).to_string());
            i += 1;
            continue;
        }
        if b == b'+' || b == b'-' || b == b'.' || b.is_ascii_digit() {
            let start = i;
            i += 1;
            let mut seen_dot = b == b'.';
            while i < bytes.len() {
                let c = bytes[i];
                if c.is_ascii_digit() {
                    i += 1;
                } else if c == b'.' && !seen_dot {
                    seen_dot = true;
                    i += 1;
                } else if (c == b'e' || c == b'E')
                    && i + 1 < bytes.len()
                    && (bytes[i + 1].is_ascii_digit()
                        || bytes[i + 1] == b'+'
                        || bytes[i + 1] == b'-')
                {
                    i += 2;
                } else {
                    break;
                }
            }
            out.push(d[start..i].to_string());
            continue;
        }
        i += 1;
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorInterpSpace {
    Rgb,
    HslShortest,
    HslClockwise,
    HslCounterClockwise,
}

pub fn interpolate_anim_color(
    from: RgbColor,
    to: RgbColor,
    t: f64,
    space: ColorInterpSpace,
) -> RgbColor {
    let u = t.clamp(0.0, 1.0);
    if space == ColorInterpSpace::Rgb {
        let r = ((from.r as f64) + ((to.r as f64) - (from.r as f64)) * u).round() as u8;
        let g = ((from.g as f64) + ((to.g as f64) - (from.g as f64)) * u).round() as u8;
        let b = ((from.b as f64) + ((to.b as f64) - (from.b as f64)) * u).round() as u8;
        return RgbColor { r, g, b };
    }
    let (h0, s0, l0) = rgb_to_hsl(from);
    let (h1, s1, l1) = rgb_to_hsl(to);
    let dh = match space {
        ColorInterpSpace::HslClockwise => {
            let mut d = h1 - h0;
            if d < 0.0 {
                d += 360.0;
            }
            d
        }
        ColorInterpSpace::HslCounterClockwise => {
            let mut d = h1 - h0;
            if d > 0.0 {
                d -= 360.0;
            }
            d
        }
        _ => {
            let mut d = h1 - h0;
            if d > 180.0 {
                d -= 360.0;
            } else if d < -180.0 {
                d += 360.0;
            }
            d
        }
    };
    let h = (h0 + dh * u).rem_euclid(360.0);
    let s = (s0 + (s1 - s0) * u).clamp(0.0, 1.0);
    let l = (l0 + (l1 - l0) * u).clamp(0.0, 1.0);
    hsl_to_rgb(h, s, l)
}

fn rgb_to_hsl(c: RgbColor) -> (f64, f64, f64) {
    let r = (c.r as f64) / 255.0;
    let g = (c.g as f64) / 255.0;
    let b = (c.b as f64) / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) * 0.5;
    let d = max - min;
    if d < 1e-9 {
        return (0.0, 0.0, l);
    }
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let h = if (max - r).abs() < 1e-9 {
        60.0 * (((g - b) / d).rem_euclid(6.0))
    } else if (max - g).abs() < 1e-9 {
        60.0 * (((b - r) / d) + 2.0)
    } else {
        60.0 * (((r - g) / d) + 4.0)
    };
    (h.rem_euclid(360.0), s, l)
}

fn hsl_to_rgb(h: f64, s: f64, l: f64) -> RgbColor {
    if s < 1e-9 {
        let v = (l * 255.0).round().clamp(0.0, 255.0) as u8;
        return RgbColor { r: v, g: v, b: v };
    }
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0).rem_euclid(2.0) - 1.0).abs());
    let m = l - c * 0.5;
    let (r1, g1, b1) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    RgbColor {
        r: ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        g: ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        b: ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    }
}

pub fn apply_smil_time_envelope(
    raw_t: f64,
    accel_pct_100k: u32,
    decel_pct_100k: u32,
    auto_reverse: bool,
    repeat_count: f64,
) -> f64 {
    let total_cycles = repeat_count.max(1.0);
    let scaled = (raw_t.clamp(0.0, 1.0) * total_cycles).min(total_cycles);
    let (cycle_idx, mut u) = if (scaled - total_cycles).abs() < 1e-9 && raw_t >= 1.0 {
        ((total_cycles.ceil() as u64).saturating_sub(1), 1.0)
    } else {
        let idx = scaled.floor() as u64;
        (idx, scaled - (idx as f64))
    };
    if auto_reverse && (cycle_idx % 2 == 1) {
        u = 1.0 - u;
    }

    let mut a = (accel_pct_100k as f64 / 100_000.0).clamp(0.0, 1.0);
    let mut d = (decel_pct_100k as f64 / 100_000.0).clamp(0.0, 1.0);
    if a + d > 1.0 {
        let sum = a + d;
        a /= sum;
        d /= sum;
    }
    if a <= 1e-6 && d <= 1e-6 {
        return u;
    }
    let v_max = 2.0 / (2.0 - a - d);
    if u < a {
        0.5 * v_max * u * u / a
    } else if u <= 1.0 - d {
        v_max * (u - 0.5 * a)
    } else {
        let rem = 1.0 - u;
        1.0 - 0.5 * v_max * rem * rem / d.max(1e-9)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextBuildGranularity {
    AllAtOnce,
    ByParagraph,
    ByWord,
    ByCharacter,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TavKeyframe {
    pub tm_norm: f64,
    pub value: Option<f64>,
    pub formula: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SmilBehaviorOp {
    SetVisibility {
        visible: bool,
    },
    PropertyTrack {
        attr_name: String,
        keyframes: Vec<TavKeyframe>,
    },
    MotionPath(CompiledMotionPath),
    ColorFade {
        target_attr: String,
        from: RgbColor,
        to: RgbColor,
        space: ColorInterpSpace,
    },
    Scale {
        from_x: f64,
        from_y: f64,
        to_x: f64,
        to_y: f64,
    },
    Rotation {
        by_deg: f64,
        to_deg: Option<f64>,
    },
    EffectFilter {
        is_exit: bool,
        filter: String,
    },
    MediaCommand {
        verb: String,
        seek_ms: u32,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct CompiledSmilChannel {
    pub shape_id: u32,
    pub paragraph_range: Option<(u32, u32)>,
    pub trigger_shape_id: Option<u32>,
    pub click_step: usize,
    pub delay_ms: u32,
    pub duration_ms: u32,
    pub accel_100k: u32,
    pub decel_100k: u32,
    pub auto_reverse: bool,
    pub repeat_count: f64,
    pub iterate_granularity: TextBuildGranularity,
    pub iterate_interval_ms: u32,
    pub reverse_paragraph_order: bool,
    pub behavior: SmilBehaviorOp,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CompiledSmilProgram {
    pub main_click_steps: usize,
    pub main_channels: Vec<CompiledSmilChannel>,
    pub interactive_triggers: HashMap<u32, Vec<CompiledSmilChannel>>,
    pub build_map: HashMap<u32, (TextBuildGranularity, bool)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EvaluatedShapeAnimState {
    pub shape_id: u32,
    pub visible: bool,
    pub opacity: f64,
    pub offset_dx_norm: f64,
    pub offset_dy_norm: f64,
    pub scale_x: f64,
    pub scale_y: f64,
    pub rotation_deg: f64,
    pub fill_color_override: Option<RgbColor>,
    pub stroke_color_override: Option<RgbColor>,
    pub revealed_unit_fraction: f64,
    pub active_media_command: Option<(String, u32)>,
}

impl Default for EvaluatedShapeAnimState {
    fn default() -> Self {
        Self {
            shape_id: 0,
            visible: true,
            opacity: 1.0,
            offset_dx_norm: 0.0,
            offset_dy_norm: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            rotation_deg: 0.0,
            fill_color_override: None,
            stroke_color_override: None,
            revealed_unit_fraction: 1.0,
            active_media_command: None,
        }
    }
}

fn parse_rgb_from_clr_container(el: &XmlElement) -> Option<RgbColor> {
    if let Some(srgb) = el.find_child("srgbClr") {
        if let Some(hex) = srgb.attr("val") {
            if hex.len() == 6 {
                let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                return Some(RgbColor { r, g, b });
            }
        }
    }
    None
}

type BehaviorTarget = (u32, Option<(u32, u32)>, String);

fn extract_target_from_cbhvr(cbhvr: &XmlElement) -> Option<BehaviorTarget> {
    let tgt = cbhvr.find_child("tgtEl")?.find_child("spTgt")?;
    let spid = tgt.attr_u32("spid")?;
    let prg = tgt
        .find_child("txEl")
        .and_then(|t| t.find_child("pRg"))
        .and_then(|r| Some((r.attr_u32("st")?, r.attr_u32("end")?)));
    let attr = cbhvr
        .find_child("attrNameLst")
        .and_then(|l| l.find_child("attrName"))
        .map(|a| a.text_content())
        .unwrap_or_default();
    Some((spid, prg, attr))
}

fn parse_ctn_timing_attrs(ctn: &XmlElement) -> (u32, u32, u32, bool, f64) {
    let dur = match ctn.attr("dur") {
        Some("indefinite") | None => 500,
        Some(v) => v.parse::<u32>().unwrap_or(500).max(1),
    };
    let accel = ctn.attr_u32("accel").unwrap_or(0);
    let decel = ctn.attr_u32("decel").unwrap_or(0);
    let auto_rev = ctn.attr_bool("autoRev").unwrap_or(false);
    let rep = match ctn.attr("repeatCount") {
        Some("indefinite") => f64::INFINITY,
        Some(s) => (s.parse::<f64>().unwrap_or(1000.0) / 1000.0).max(1.0),
        None => 1.0,
    };
    (dur, accel, decel, auto_rev, rep)
}

fn collect_behaviors_in_subtree(
    el: &XmlElement,
    click_step: usize,
    trigger_spid: Option<u32>,
    inherited_delay: u32,
    inherited_iter: (TextBuildGranularity, u32),
    build_map: &HashMap<u32, (TextBuildGranularity, bool)>,
    out: &mut Vec<CompiledSmilChannel>,
) {
    let mut local_delay = inherited_delay;
    let mut local_iter = inherited_iter;
    if let Some(ctn) = el.find_child("cTn") {
        if let Some(st) = ctn
            .find_child("stCondLst")
            .and_then(|s| s.find_child("cond"))
        {
            if let Some(d) = st.attr("delay").and_then(|v| v.parse::<u32>().ok()) {
                local_delay = local_delay.saturating_add(d);
            }
        }
        if let Some(it) = ctn.find_child("iterate") {
            let gran = match it.attr("type").unwrap_or("el") {
                "wd" => TextBuildGranularity::ByWord,
                "lt" => TextBuildGranularity::ByCharacter,
                _ => TextBuildGranularity::ByParagraph,
            };
            let iv = it
                .find_child("tmAbs")
                .and_then(|t| t.attr_u32("val"))
                .or_else(|| {
                    it.find_child("tmPct")
                        .and_then(|t| t.attr_u32("val"))
                        .map(|p| (p / 100).max(20))
                })
                .unwrap_or(80);
            local_iter = (gran, iv);
        }
    }

    match el.local_name() {
        "set" => {
            if let Some(cb) = el.find_child("cBhvr") {
                if let Some((spid, prg, attr)) = extract_target_from_cbhvr(cb) {
                    let (dur, accel, decel, auto_rev, rep) = cb
                        .find_child("cTn")
                        .map(parse_ctn_timing_attrs)
                        .unwrap_or((1, 0, 0, false, 1.0));
                    let to_str = el
                        .find_child("to")
                        .and_then(|t| t.find_child("strVal"))
                        .and_then(|s| s.attr("val"))
                        .unwrap_or("visible");
                    if attr.contains("visibility") {
                        let (b_gran, rev) = build_map
                            .get(&spid)
                            .copied()
                            .unwrap_or((local_iter.0, false));
                        out.push(CompiledSmilChannel {
                            shape_id: spid,
                            paragraph_range: prg,
                            trigger_shape_id: trigger_spid,
                            click_step,
                            delay_ms: local_delay,
                            duration_ms: dur,
                            accel_100k: accel,
                            decel_100k: decel,
                            auto_reverse: auto_rev,
                            repeat_count: rep,
                            iterate_granularity: b_gran,
                            iterate_interval_ms: local_iter.1,
                            reverse_paragraph_order: rev,
                            behavior: SmilBehaviorOp::SetVisibility {
                                visible: !to_str.eq_ignore_ascii_case("hidden"),
                            },
                        });
                    }
                }
            }
            return;
        }
        "anim" => {
            if let Some(cb) = el.find_child("cBhvr") {
                if let Some((spid, prg, attr)) = extract_target_from_cbhvr(cb) {
                    let (dur, accel, decel, auto_rev, rep) = cb
                        .find_child("cTn")
                        .map(parse_ctn_timing_attrs)
                        .unwrap_or((500, 0, 0, false, 1.0));
                    let mut keyframes = Vec::new();
                    if let Some(tl) = el.find_child("tavLst") {
                        for tav in tl.child_elements() {
                            if tav.local_name() == "tav" {
                                let tm = tav.attr_u32("tm").unwrap_or(0) as f64 / 100_000.0;
                                let fmla = tav.attr("fmla").map(|s| s.to_string());
                                let val = tav.find_child("val").and_then(|v| {
                                    v.find_child("fltVal")
                                        .or_else(|| v.find_child("strVal"))
                                        .and_then(|fv| fv.attr("val"))
                                        .and_then(|s| s.parse::<f64>().ok())
                                });
                                keyframes.push(TavKeyframe {
                                    tm_norm: tm.clamp(0.0, 1.0),
                                    value: val,
                                    formula: fmla,
                                });
                            }
                        }
                    }
                    if keyframes.is_empty() {
                        let f_v = el.attr("from").and_then(|s| s.parse::<f64>().ok());
                        let t_v = el.attr("to").and_then(|s| s.parse::<f64>().ok());
                        keyframes.push(TavKeyframe {
                            tm_norm: 0.0,
                            value: f_v,
                            formula: None,
                        });
                        keyframes.push(TavKeyframe {
                            tm_norm: 1.0,
                            value: t_v,
                            formula: None,
                        });
                    }
                    let (b_gran, rev) = build_map
                        .get(&spid)
                        .copied()
                        .unwrap_or((local_iter.0, false));
                    out.push(CompiledSmilChannel {
                        shape_id: spid,
                        paragraph_range: prg,
                        trigger_shape_id: trigger_spid,
                        click_step,
                        delay_ms: local_delay,
                        duration_ms: dur,
                        accel_100k: accel,
                        decel_100k: decel,
                        auto_reverse: auto_rev,
                        repeat_count: rep,
                        iterate_granularity: b_gran,
                        iterate_interval_ms: local_iter.1,
                        reverse_paragraph_order: rev,
                        behavior: SmilBehaviorOp::PropertyTrack {
                            attr_name: attr,
                            keyframes,
                        },
                    });
                }
            }
            return;
        }
        "animMotion" => {
            if let Some(cb) = el.find_child("cBhvr") {
                if let Some((spid, prg, _)) = extract_target_from_cbhvr(cb) {
                    let (dur, accel, decel, auto_rev, rep) = cb
                        .find_child("cTn")
                        .map(parse_ctn_timing_attrs)
                        .unwrap_or((800, 0, 0, false, 1.0));
                    let path_d = el.attr("path").unwrap_or("M 0 0 L 0.25 0");
                    let r_ang = el.attr_i32("rAng").unwrap_or(0) as f64 / 60_000.0;
                    let auto_rot = el.attr("ptsTypes").is_some_and(|s| s.contains('A'));
                    let compiled_path =
                        CompiledMotionPath::parse_svg_motion_path(path_d, auto_rot, r_ang);
                    out.push(CompiledSmilChannel {
                        shape_id: spid,
                        paragraph_range: prg,
                        trigger_shape_id: trigger_spid,
                        click_step,
                        delay_ms: local_delay,
                        duration_ms: dur,
                        accel_100k: accel,
                        decel_100k: decel,
                        auto_reverse: auto_rev,
                        repeat_count: rep,
                        iterate_granularity: local_iter.0,
                        iterate_interval_ms: local_iter.1,
                        reverse_paragraph_order: false,
                        behavior: SmilBehaviorOp::MotionPath(compiled_path),
                    });
                }
            }
            return;
        }
        "animClr" => {
            if let Some(cb) = el.find_child("cBhvr") {
                if let Some((spid, prg, attr)) = extract_target_from_cbhvr(cb) {
                    let (dur, accel, decel, auto_rev, rep) = cb
                        .find_child("cTn")
                        .map(parse_ctn_timing_attrs)
                        .unwrap_or((500, 0, 0, false, 1.0));
                    let from_c = el
                        .find_child("from")
                        .and_then(parse_rgb_from_clr_container)
                        .unwrap_or(RgbColor::WHITE);
                    let to_c = el
                        .find_child("to")
                        .and_then(parse_rgb_from_clr_container)
                        .unwrap_or(RgbColor::BLACK);
                    let space = if el.attr("clrSpc") == Some("hsl") {
                        match el.attr("dir") {
                            Some("cw") => ColorInterpSpace::HslClockwise,
                            Some("ccw") => ColorInterpSpace::HslCounterClockwise,
                            _ => ColorInterpSpace::HslShortest,
                        }
                    } else {
                        ColorInterpSpace::Rgb
                    };
                    out.push(CompiledSmilChannel {
                        shape_id: spid,
                        paragraph_range: prg,
                        trigger_shape_id: trigger_spid,
                        click_step,
                        delay_ms: local_delay,
                        duration_ms: dur,
                        accel_100k: accel,
                        decel_100k: decel,
                        auto_reverse: auto_rev,
                        repeat_count: rep,
                        iterate_granularity: local_iter.0,
                        iterate_interval_ms: local_iter.1,
                        reverse_paragraph_order: false,
                        behavior: SmilBehaviorOp::ColorFade {
                            target_attr: attr,
                            from: from_c,
                            to: to_c,
                            space,
                        },
                    });
                }
            }
            return;
        }
        "animScale" => {
            if let Some(cb) = el.find_child("cBhvr") {
                if let Some((spid, prg, _)) = extract_target_from_cbhvr(cb) {
                    let (dur, accel, decel, auto_rev, rep) = cb
                        .find_child("cTn")
                        .map(parse_ctn_timing_attrs)
                        .unwrap_or((500, 0, 0, false, 1.0));
                    let (fx, fy) = el
                        .find_child("from")
                        .map(|f| {
                            (
                                f.attr_i32("x").unwrap_or(100_000) as f64 / 100_000.0,
                                f.attr_i32("y").unwrap_or(100_000) as f64 / 100_000.0,
                            )
                        })
                        .unwrap_or((1.0, 1.0));
                    let (tx, ty) = el
                        .find_child("to")
                        .or_else(|| el.find_child("by"))
                        .map(|t| {
                            (
                                t.attr_i32("x").unwrap_or(100_000) as f64 / 100_000.0,
                                t.attr_i32("y").unwrap_or(100_000) as f64 / 100_000.0,
                            )
                        })
                        .unwrap_or((1.25, 1.25));
                    out.push(CompiledSmilChannel {
                        shape_id: spid,
                        paragraph_range: prg,
                        trigger_shape_id: trigger_spid,
                        click_step,
                        delay_ms: local_delay,
                        duration_ms: dur,
                        accel_100k: accel,
                        decel_100k: decel,
                        auto_reverse: auto_rev,
                        repeat_count: rep,
                        iterate_granularity: local_iter.0,
                        iterate_interval_ms: local_iter.1,
                        reverse_paragraph_order: false,
                        behavior: SmilBehaviorOp::Scale {
                            from_x: fx,
                            from_y: fy,
                            to_x: tx,
                            to_y: ty,
                        },
                    });
                }
            }
            return;
        }
        "animRot" => {
            if let Some(cb) = el.find_child("cBhvr") {
                if let Some((spid, prg, _)) = extract_target_from_cbhvr(cb) {
                    let (dur, accel, decel, auto_rev, rep) = cb
                        .find_child("cTn")
                        .map(parse_ctn_timing_attrs)
                        .unwrap_or((500, 0, 0, false, 1.0));
                    let by_deg = el.attr_i32("by").unwrap_or(0) as f64 / 60_000.0;
                    let to_deg = el.attr_i32("to").map(|v| v as f64 / 60_000.0);
                    out.push(CompiledSmilChannel {
                        shape_id: spid,
                        paragraph_range: prg,
                        trigger_shape_id: trigger_spid,
                        click_step,
                        delay_ms: local_delay,
                        duration_ms: dur,
                        accel_100k: accel,
                        decel_100k: decel,
                        auto_reverse: auto_rev,
                        repeat_count: rep,
                        iterate_granularity: local_iter.0,
                        iterate_interval_ms: local_iter.1,
                        reverse_paragraph_order: false,
                        behavior: SmilBehaviorOp::Rotation { by_deg, to_deg },
                    });
                }
            }
            return;
        }
        "animEffect" => {
            if let Some(cb) = el.find_child("cBhvr") {
                if let Some((spid, prg, _)) = extract_target_from_cbhvr(cb) {
                    let (dur, accel, decel, auto_rev, rep) = cb
                        .find_child("cTn")
                        .map(parse_ctn_timing_attrs)
                        .unwrap_or((500, 0, 0, false, 1.0));
                    let is_exit = el
                        .attr("transition")
                        .map(|s| s.eq_ignore_ascii_case("out"))
                        .unwrap_or(false);
                    let filter = el.attr("filter").unwrap_or("fade").to_string();
                    let (b_gran, rev) = build_map
                        .get(&spid)
                        .copied()
                        .unwrap_or((local_iter.0, false));
                    out.push(CompiledSmilChannel {
                        shape_id: spid,
                        paragraph_range: prg,
                        trigger_shape_id: trigger_spid,
                        click_step,
                        delay_ms: local_delay,
                        duration_ms: dur,
                        accel_100k: accel,
                        decel_100k: decel,
                        auto_reverse: auto_rev,
                        repeat_count: rep,
                        iterate_granularity: b_gran,
                        iterate_interval_ms: local_iter.1,
                        reverse_paragraph_order: rev,
                        behavior: SmilBehaviorOp::EffectFilter { is_exit, filter },
                    });
                }
            }
            return;
        }
        "cmd" => {
            if let Some(cb) = el.find_child("cBhvr") {
                if let Some((spid, prg, _)) = extract_target_from_cbhvr(cb) {
                    let raw_cmd = el.attr("cmd").unwrap_or("play").to_string();
                    let seek_ms = if let Some(inner) = raw_cmd
                        .strip_prefix("playFrom(")
                        .and_then(|s| s.strip_suffix(')'))
                    {
                        (inner.parse::<f64>().unwrap_or(0.0) * 1000.0).round() as u32
                    } else {
                        0
                    };
                    out.push(CompiledSmilChannel {
                        shape_id: spid,
                        paragraph_range: prg,
                        trigger_shape_id: trigger_spid,
                        click_step,
                        delay_ms: local_delay,
                        duration_ms: 1,
                        accel_100k: 0,
                        decel_100k: 0,
                        auto_reverse: false,
                        repeat_count: 1.0,
                        iterate_granularity: TextBuildGranularity::AllAtOnce,
                        iterate_interval_ms: 0,
                        reverse_paragraph_order: false,
                        behavior: SmilBehaviorOp::MediaCommand {
                            verb: raw_cmd,
                            seek_ms,
                        },
                    });
                }
            }
            return;
        }
        _ => {}
    }

    for child in el.child_elements() {
        collect_behaviors_in_subtree(
            child,
            click_step,
            trigger_spid,
            local_delay,
            local_iter,
            build_map,
            out,
        );
    }
}

fn extract_ctn_delay_ms(ctn: &XmlElement) -> u32 {
    ctn.find_child("stCondLst")
        .and_then(|s| s.find_child("cond"))
        .and_then(|c| c.attr("delay"))
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(0)
}

fn max_subtree_duration_ms(el: &XmlElement) -> u32 {
    let mut best = 0u32;
    if let Some(ctn) = el.find_child("cTn") {
        if let Some(dur) = ctn.attr("dur").and_then(|v| v.parse::<u32>().ok()) {
            let rep = match ctn.attr("repeatCount") {
                Some("indefinite") => 1.0,
                Some(s) => (s.parse::<f64>().unwrap_or(1000.0) / 1000.0).clamp(1.0, 100.0),
                None => 1.0,
            };
            let eff = ((dur as f64) * rep).round() as u32;
            best = best.max(eff);
        }
    }
    for ch in el.child_elements() {
        best = best.max(max_subtree_duration_ms(ch));
    }
    best
}

fn has_direct_behavior_child(el: &XmlElement) -> bool {
    let Some(ct_lst) = el
        .find_child("cTn")
        .and_then(|c| c.find_child("childTnLst"))
    else {
        return false;
    };
    ct_lst.child_elements().any(|ch| {
        matches!(
            ch.local_name(),
            "set"
                | "anim"
                | "animEffect"
                | "animMotion"
                | "animClr"
                | "animScale"
                | "animRot"
                | "cmd"
        )
    })
}

#[allow(clippy::too_many_arguments)]
fn collect_seq_steps(
    el: &XmlElement,
    trigger_spid: Option<u32>,
    click_counter: &mut usize,
    last_start_delay: &mut u32,
    running_after_delay: &mut u32,
    inherited_delay: u32,
    build_map: &HashMap<u32, (TextBuildGranularity, bool)>,
    out: &mut Vec<CompiledSmilChannel>,
) {
    let ctn = el.find_child("cTn");
    let ntype = ctn.and_then(|c| c.attr("nodeType"));
    let own_delay = ctn.map(extract_ctn_delay_ms).unwrap_or(0);

    let is_effect_group = matches!(
        ntype,
        Some("clickEffect" | "withEffect" | "afterEffect" | "clickPar" | "withPar" | "afterPar")
    ) || has_direct_behavior_child(el);

    if is_effect_group {
        let base_delay = match ntype {
            Some("withEffect" | "withPar") => {
                if *click_counter == 0 {
                    *click_counter = 1;
                }
                last_start_delay.saturating_add(own_delay)
            }
            Some("afterEffect" | "afterPar") => {
                if *click_counter == 0 {
                    *click_counter = 1;
                }
                running_after_delay.saturating_add(own_delay)
            }
            _ => {
                *click_counter += 1;
                *last_start_delay = 0;
                *running_after_delay = 0;
                inherited_delay.saturating_add(own_delay)
            }
        };
        let dur_ms = max_subtree_duration_ms(el).max(1);
        *last_start_delay = base_delay;
        *running_after_delay = (*running_after_delay).max(base_delay.saturating_add(dur_ms));

        if let Some(ct_lst) = ctn.and_then(|c| c.find_child("childTnLst")) {
            let mut local_iter = (TextBuildGranularity::AllAtOnce, 0u32);
            if let Some(it) = ctn.and_then(|c| c.find_child("iterate")) {
                let gran = match it.attr("type").unwrap_or("el") {
                    "wd" => TextBuildGranularity::ByWord,
                    "lt" => TextBuildGranularity::ByCharacter,
                    _ => TextBuildGranularity::ByParagraph,
                };
                let iv = it
                    .find_child("tmAbs")
                    .and_then(|t| t.attr_u32("val"))
                    .or_else(|| {
                        it.find_child("tmPct")
                            .and_then(|t| t.attr_u32("val"))
                            .map(|p| (p / 100).max(20))
                    })
                    .unwrap_or(80);
                local_iter = (gran, iv);
            }
            for child in ct_lst.child_elements() {
                collect_behaviors_in_subtree(
                    child,
                    *click_counter,
                    trigger_spid,
                    base_delay,
                    local_iter,
                    build_map,
                    out,
                );
            }
        }
        return;
    }

    let next_delay = inherited_delay.saturating_add(own_delay);
    if let Some(ct_lst) = ctn.and_then(|c| c.find_child("childTnLst")) {
        for child in ct_lst.child_elements() {
            collect_seq_steps(
                child,
                trigger_spid,
                click_counter,
                last_start_delay,
                running_after_delay,
                next_delay,
                build_map,
                out,
            );
        }
    }
}

pub fn compile_smil_timing_element(timing_el: &XmlElement) -> CompiledSmilProgram {
    let mut prog = CompiledSmilProgram::default();

    if let Some(bld_lst) = timing_el.find_child("bldLst") {
        for bp in bld_lst.child_elements() {
            if bp.local_name() == "bldP" {
                if let Some(spid) = bp.attr_u32("spid") {
                    let gran = match bp.attr("bld").unwrap_or("p") {
                        "allAtOnce" => TextBuildGranularity::AllAtOnce,
                        "word" => TextBuildGranularity::ByWord,
                        "char" => TextBuildGranularity::ByCharacter,
                        _ => TextBuildGranularity::ByParagraph,
                    };
                    let rev = bp.attr_bool("rev").unwrap_or(false);
                    prog.build_map.insert(spid, (gran, rev));
                }
            }
        }
    }

    let root_children = match timing_el
        .find_child("tnLst")
        .and_then(|t| t.find_child("par"))
        .and_then(|p| p.find_child("cTn"))
        .and_then(|c| c.find_child("childTnLst"))
    {
        Some(c) => c,
        None => return prog,
    };

    for seq in root_children.child_elements() {
        if seq.local_name() != "seq" {
            continue;
        }
        let seq_ctn = match seq.find_child("cTn") {
            Some(c) => c,
            None => continue,
        };
        let node_type = seq_ctn.attr("nodeType").unwrap_or("mainSeq");
        if node_type == "interactiveSeq" {
            let trig_spid = seq_ctn
                .find_child("stCondLst")
                .and_then(|s| s.find_child("cond"))
                .and_then(|c| c.find_child("tgtEl"))
                .and_then(|t| t.find_child("spTgt"))
                .and_then(|sp| sp.attr_u32("spid"));
            if let Some(tsp) = trig_spid {
                let mut channels = Vec::new();
                let mut step_idx = 0usize;
                let mut last_start = 0u32;
                let mut running_after = 0u32;
                if let Some(ct_lst) = seq_ctn.find_child("childTnLst") {
                    for par in ct_lst.child_elements() {
                        collect_seq_steps(
                            par,
                            Some(tsp),
                            &mut step_idx,
                            &mut last_start,
                            &mut running_after,
                            0,
                            &prog.build_map,
                            &mut channels,
                        );
                    }
                }
                prog.interactive_triggers.insert(tsp, channels);
            }
        } else {
            let mut click_counter = 0usize;
            let mut last_start = 0u32;
            let mut running_after = 0u32;
            if let Some(ct_lst) = seq_ctn.find_child("childTnLst") {
                for click_group in ct_lst.child_elements() {
                    collect_seq_steps(
                        click_group,
                        None,
                        &mut click_counter,
                        &mut last_start,
                        &mut running_after,
                        0,
                        &prog.build_map,
                        &mut prog.main_channels,
                    );
                }
            }
            prog.main_click_steps = click_counter;
        }
    }
    prog
}

fn eval_channel_progress(
    ch: &CompiledSmilChannel,
    click_step: usize,
    elapsed_ms_in_step: u32,
) -> (f64, f64, bool) {
    if ch.click_step < click_step {
        let env_t = if ch.repeat_count.is_infinite() {
            if ch.auto_reverse {
                0.0
            } else {
                1.0
            }
        } else {
            apply_smil_time_envelope(
                1.0,
                ch.accel_100k,
                ch.decel_100k,
                ch.auto_reverse,
                ch.repeat_count,
            )
        };
        return (1.0, env_t, true);
    }
    if elapsed_ms_in_step < ch.delay_ms {
        return (0.0, 0.0, false);
    }
    let dt_ms = (elapsed_ms_in_step - ch.delay_ms) as f64;
    let single_dur = (ch.duration_ms.max(1)) as f64;
    if ch.repeat_count.is_infinite() {
        let cycle_idx = (dt_ms / single_dur).floor() as u64;
        let mut u = (dt_ms - (cycle_idx as f64) * single_dur) / single_dur;
        if ch.auto_reverse && (cycle_idx % 2 == 1) {
            u = 1.0 - u;
        }
        let env_t = apply_smil_time_envelope(u, ch.accel_100k, ch.decel_100k, false, 1.0);
        return ((dt_ms / single_dur).min(1.0), env_t, true);
    }
    let cycles = if ch.auto_reverse {
        (ch.repeat_count.max(1.0) * 2.0).max(2.0)
    } else {
        ch.repeat_count.max(1.0)
    };
    let total_dur = single_dur * cycles;
    let raw_t = (dt_ms / total_dur).clamp(0.0, 1.0);
    let env_t =
        apply_smil_time_envelope(raw_t, ch.accel_100k, ch.decel_100k, ch.auto_reverse, cycles);
    (raw_t, env_t, true)
}

pub fn evaluate_channels_at(
    channels: &[CompiledSmilChannel],
    shape_geometry_norm: &HashMap<u32, (f64, f64, f64, f64)>,
    click_step: usize,
    elapsed_ms_in_step: u32,
) -> HashMap<u32, EvaluatedShapeAnimState> {
    let mut states: HashMap<u32, EvaluatedShapeAnimState> = HashMap::new();
    for ch in channels {
        let entry = states
            .entry(ch.shape_id)
            .or_insert_with(|| EvaluatedShapeAnimState {
                shape_id: ch.shape_id,
                ..EvaluatedShapeAnimState::default()
            });
        if ch.click_step > click_step {
            match ch.behavior {
                SmilBehaviorOp::SetVisibility { visible: true }
                | SmilBehaviorOp::EffectFilter { is_exit: false, .. } => {
                    entry.visible = false;
                }
                _ => {}
            }
            continue;
        }
        let (local_t, env_t, started) = eval_channel_progress(ch, click_step, elapsed_ms_in_step);
        if !started {
            match ch.behavior {
                SmilBehaviorOp::SetVisibility { visible: true }
                | SmilBehaviorOp::EffectFilter { is_exit: false, .. } => {
                    entry.visible = false;
                }
                _ => {}
            }
            continue;
        }
        let &(px, py, pw, ph) = shape_geometry_norm
            .get(&ch.shape_id)
            .unwrap_or(&(0.5, 0.5, 0.25, 0.20));

        if ch.iterate_granularity != TextBuildGranularity::AllAtOnce {
            entry.revealed_unit_fraction = env_t;
        }

        match ch.behavior {
            SmilBehaviorOp::SetVisibility { visible } => {
                if local_t > 0.0 || ch.delay_ms == 0 || elapsed_ms_in_step >= ch.delay_ms {
                    entry.visible = visible;
                }
            }
            SmilBehaviorOp::EffectFilter {
                is_exit,
                ref filter,
            } => {
                let filt = filter.to_ascii_lowercase();
                if is_exit {
                    if local_t >= 1.0 && !ch.auto_reverse && !ch.repeat_count.is_infinite() {
                        entry.visible = false;
                    } else if env_t > 0.0 {
                        entry.opacity = (entry.opacity * (1.0 - env_t)).clamp(0.0, 1.0);
                    }
                } else {
                    entry.visible = true;
                    if env_t < 1.0 {
                        if filt.starts_with("slide") || filt.starts_with("fly") {
                            let rem = 1.0 - env_t;
                            let (dx, dy) = if filt.contains("right") {
                                (0.35 * rem, 0.0)
                            } else if filt.contains("up") || filt.contains("top") {
                                (0.0, -0.35 * rem)
                            } else if filt.contains("down") || filt.contains("bottom") {
                                (0.0, 0.35 * rem)
                            } else {
                                (-0.35 * rem, 0.0)
                            };
                            entry.offset_dx_norm += dx;
                            entry.offset_dy_norm += dy;
                            entry.opacity =
                                (entry.opacity * (env_t * 1.5).min(1.0)).clamp(0.0, 1.0);
                        } else if filt.starts_with("box")
                            || filt.starts_with("zoom")
                            || filt.starts_with("circle")
                        {
                            let sc = 0.2 + 0.8 * env_t;
                            entry.scale_x *= sc;
                            entry.scale_y *= sc;
                            entry.opacity = (entry.opacity * env_t).clamp(0.0, 1.0);
                        } else {
                            entry.opacity = (entry.opacity * env_t).clamp(0.0, 1.0);
                        }
                    }
                }
            }
            SmilBehaviorOp::PropertyTrack {
                ref attr_name,
                ref keyframes,
            } => {
                let val = eval_tav_track(
                    keyframes,
                    env_t,
                    &SmilShapeVars {
                        ppt_x: px,
                        ppt_y: py,
                        ppt_w: pw,
                        ppt_h: ph,
                        base_val: 0.0,
                        progress: env_t,
                    },
                );
                let attr_l = attr_name.to_ascii_lowercase();
                if attr_l == "ppt_x" {
                    entry.offset_dx_norm = val - px;
                } else if attr_l == "ppt_y" {
                    entry.offset_dy_norm = val - py;
                } else if attr_l == "ppt_w" && pw > 1e-6 {
                    entry.scale_x = (val / pw).max(0.0);
                } else if attr_l == "ppt_h" && ph > 1e-6 {
                    entry.scale_y = (val / ph).max(0.0);
                } else if attr_l.contains("opacity") {
                    entry.opacity = val.clamp(0.0, 1.0);
                } else if attr_l == "r" || attr_l.contains("rotation") {
                    entry.rotation_deg = val;
                }
            }
            SmilBehaviorOp::MotionPath(ref mp) => {
                let (dx, dy, rot) = mp.sample_at(env_t);
                entry.offset_dx_norm += dx;
                entry.offset_dy_norm += dy;
                if mp.auto_rotate_tangent || mp.origin_angle_deg.abs() > 1e-6 {
                    entry.rotation_deg = rot;
                }
            }
            SmilBehaviorOp::ColorFade {
                ref target_attr,
                from,
                to,
                space,
            } => {
                let c = interpolate_anim_color(from, to, env_t, space);
                if target_attr.to_ascii_lowercase().contains("stroke") {
                    entry.stroke_color_override = Some(c);
                } else {
                    entry.fill_color_override = Some(c);
                }
            }
            SmilBehaviorOp::Scale {
                from_x,
                from_y,
                to_x,
                to_y,
            } => {
                entry.scale_x = from_x + (to_x - from_x) * env_t;
                entry.scale_y = from_y + (to_y - from_y) * env_t;
            }
            SmilBehaviorOp::Rotation { by_deg, to_deg } => {
                entry.rotation_deg = match to_deg {
                    Some(target) => target * env_t,
                    None => entry.rotation_deg + by_deg * env_t,
                };
            }
            SmilBehaviorOp::MediaCommand { ref verb, seek_ms } => {
                if local_t > 0.0 || ch.delay_ms == 0 {
                    entry.active_media_command = Some((verb.clone(), seek_ms));
                }
            }
        }
    }
    states
}

fn eval_tav_track(keyframes: &[TavKeyframe], t: f64, vars: &SmilShapeVars) -> f64 {
    if keyframes.is_empty() {
        return vars.base_val;
    }
    let eval_kf = |kf: &TavKeyframe| -> f64 {
        let base = kf.value.unwrap_or(vars.base_val);
        match kf.formula {
            Some(ref f) => {
                let mut v = *vars;
                v.base_val = base;
                SmilFormulaEvaluator::eval(f, &v)
            }
            None => base,
        }
    };
    if keyframes.len() == 1 || t <= keyframes[0].tm_norm {
        return eval_kf(&keyframes[0]);
    }
    let last = &keyframes[keyframes.len() - 1];
    if t >= last.tm_norm {
        return eval_kf(last);
    }
    let mut hi = 1usize;
    while hi + 1 < keyframes.len() && keyframes[hi].tm_norm < t {
        hi += 1;
    }
    let k0 = &keyframes[hi - 1];
    let k1 = &keyframes[hi];
    let span = (k1.tm_norm - k0.tm_norm).max(1e-9);
    let u = ((t - k0.tm_norm) / span).clamp(0.0, 1.0);
    let v0 = eval_kf(k0);
    let v1 = eval_kf(k1);
    v0 + (v1 - v0) * u
}

impl PresentationSession {
    pub fn compile_slide_smil_program(
        &self,
        slide_index: usize,
    ) -> Result<CompiledSmilProgram, EngineError> {
        self.ensure_live_slide_doc(slide_index)?;
        let docs = self.live_slide_docs.borrow();
        let doc = docs
            .get(&slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?;
        match doc.root.find_child("timing") {
            Some(t) => Ok(compile_smil_timing_element(t)),
            None => Ok(CompiledSmilProgram::default()),
        }
    }

    pub fn evaluate_slide_smil_snapshot(
        &self,
        slide_index: usize,
        click_step: usize,
        elapsed_ms_in_step: u32,
        triggered_shape_id: Option<u32>,
    ) -> Result<HashMap<u32, EvaluatedShapeAnimState>, EngineError> {
        let prog = self.compile_slide_smil_program(slide_index)?;
        let resolved = self.resolve_slide(slide_index)?;
        let sw = (self.slide_width.0.max(1)) as f64;
        let sh = (self.slide_height.0.max(1)) as f64;
        let mut geom_norm = HashMap::new();
        for n in &resolved.nodes {
            let cx_n = (n.local_xfrm.cx.0 as f64) / sw;
            let cy_n = (n.local_xfrm.cy.0 as f64) / sh;
            let x_n = ((n.local_xfrm.x.0 as f64) / sw) + cx_n * 0.5;
            let y_n = ((n.local_xfrm.y.0 as f64) / sh) + cy_n * 0.5;
            geom_norm.insert(n.id, (x_n, y_n, cx_n, cy_n));
        }
        let channels: &[CompiledSmilChannel] = match triggered_shape_id {
            Some(tsp) => prog
                .interactive_triggers
                .get(&tsp)
                .map(|v| v.as_slice())
                .unwrap_or(&[]),
            None => &prog.main_channels,
        };
        Ok(evaluate_channels_at(
            channels,
            &geom_norm,
            click_step,
            elapsed_ms_in_step,
        ))
    }

    pub fn set_slide_motion_animation(
        &mut self,
        slide_index: usize,
        shape_id: u32,
        svg_motion_path: &str,
        duration_ms: u32,
        accel_decel_100k: (u32, u32),
        trigger_on_shape_id: Option<u32>,
    ) -> Result<(), EngineError> {
        let (accel_pct_100k, decel_pct_100k) = accel_decel_100k;
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        doc.root.children.retain(|n| match n {
            XmlNode::Element(e) => e.local_name() != "timing",
            _ => true,
        });

        let seq_node_attr = match trigger_on_shape_id {
            Some(tsp) => format!(
                r#"nodeType="interactiveSeq"><p:stCondLst><p:cond evt="onClick" delay="0"><p:tgtEl><p:spTgt spid="{}"/></p:tgtEl></p:cond></p:stCondLst>"#,
                tsp
            ),
            None => r#"nodeType="mainSeq">"#.to_string(),
        };
        let timing_fragment = format!(
            r#"<p:timing xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:tnLst>
    <p:par>
      <p:cTn id="1" dur="indefinite" restart="never" nodeType="tmRoot">
        <p:childTnLst>
          <p:seq concurrent="1" nextAc="seek">
            <p:cTn id="2" dur="indefinite" {seq_hdr}
              <p:childTnLst>
                <p:par>
                  <p:cTn id="3" fill="hold">
                    <p:childTnLst>
                      <p:par>
                        <p:cTn id="4" fill="hold" nodeType="clickEffect">
                          <p:childTnLst>
                            <p:animMotion origin="layout" path="{path}" pathEditMode="relative" ptsTypes="A">
                              <p:cBhvr>
                                <p:cTn id="5" dur="{dur}" accel="{acc}" decel="{dec}" fill="hold"/>
                                <p:tgtEl><p:spTgt spid="{spid}"/></p:tgtEl>
                              </p:cBhvr>
                            </p:animMotion>
                          </p:childTnLst>
                        </p:cTn>
                      </p:par>
                    </p:childTnLst>
                  </p:cTn>
                </p:par>
              </p:childTnLst>
            </p:cTn>
          </p:seq>
        </p:childTnLst>
      </p:cTn>
    </p:par>
  </p:tnLst>
</p:timing>"#,
            seq_hdr = seq_node_attr,
            path = svg_motion_path,
            dur = duration_ms.max(50),
            acc = accel_pct_100k.min(50_000),
            dec = decel_pct_100k.min(50_000),
            spid = shape_id,
        );
        let parsed_timing = parse_xml(&timing_fragment)?;
        doc.root.children.push(XmlNode::Element(parsed_timing.root));
        canonicalize_ooxml_element(&mut doc.root);

        let mut tx = PartTransaction::new();
        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        let _ = XmlDocument::new(None, XmlElement::new("unused"));
        let _ = Emu(0);
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }
}
