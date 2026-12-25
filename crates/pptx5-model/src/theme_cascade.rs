//! Perceptual Color Space Conversions (sRGB <-> CIE XYZ <-> CIE Lab <-> OKLab),
//! CIEDE2000 Perceptual Color Difference (`delta_e_2000`), WCAG 2.1 Contrast Ratio Solver,
//! and ECMA-376 Theme Cascade (`a:clrScheme` + `p:clrMapOvr`) Engine (`pptx5-model`).

use crate::{RgbColor, ThemePalette};
use std::collections::BTreeMap;
use std::f64::consts::PI;

/// CIE 1976 L*a*b* perceptual color (D65 illuminant).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CieLab {
    pub l: f64,
    pub a: f64,
    pub b: f64,
}

/// OKLab perceptual color (Björn Ottosson) ideal for smooth perceptually uniform gradient blending.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OkLab {
    pub l: f64,
    pub a: f64,
    pub b: f64,
}

#[inline]
fn srgb_to_lin(c: u8) -> f64 {
    let v = (c as f64) / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
fn lin_to_srgb(v: f64) -> u8 {
    let c = v.clamp(0.0, 1.0);
    let s = if c <= 0.0031308 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0).round().clamp(0.0, 255.0) as u8
}

/// Converts sRGB to CIE Lab (D65 reference white).
pub fn rgb_to_cielab(c: RgbColor) -> CieLab {
    let r = srgb_to_lin(c.r);
    let g = srgb_to_lin(c.g);
    let b = srgb_to_lin(c.b);

    let x = (r * 0.4124564 + g * 0.3575761 + b * 0.1804375) / 0.95047;
    let y = r * 0.2126729 + g * 0.7151522 + b * 0.0721750;
    let z = (r * 0.0193339 + g * 0.1191920 + b * 0.9503041) / 1.08883;

    let f = |t: f64| -> f64 {
        if t > 0.008856 {
            t.cbrt()
        } else {
            7.787 * t + 16.0 / 116.0
        }
    };
    let fx = f(x);
    let fy = f(y);
    let fz = f(z);
    CieLab {
        l: 116.0 * fy - 16.0,
        a: 500.0 * (fx - fy),
        b: 200.0 * (fy - fz),
    }
}

/// Exact CIEDE2000 perceptual color difference between two sRGB colors.
pub fn delta_e_2000(c1: RgbColor, c2: RgbColor) -> f64 {
    let lab1 = rgb_to_cielab(c1);
    let lab2 = rgb_to_cielab(c2);

    let c1_ab = lab1.a.hypot(lab1.b);
    let c2_ab = lab2.a.hypot(lab2.b);
    let c_bar = 0.5 * (c1_ab + c2_ab);
    let c_bar7 = c_bar.powi(7);
    let g = 0.5 * (1.0 - (c_bar7 / (c_bar7 + 25.0f64.powi(7))).sqrt());

    let a1p = (1.0 + g) * lab1.a;
    let a2p = (1.0 + g) * lab2.a;
    let c1p = a1p.hypot(lab1.b);
    let c2p = a2p.hypot(lab2.b);

    let h_deg = |b: f64, ap: f64| -> f64 {
        if b.abs() < 1e-12 && ap.abs() < 1e-12 {
            0.0
        } else {
            b.atan2(ap).to_degrees().rem_euclid(360.0)
        }
    };
    let h1p = h_deg(lab1.b, a1p);
    let h2p = h_deg(lab2.b, a2p);

    let dlp = lab2.l - lab1.l;
    let dcp = c2p - c1p;
    let dhp = if c1p * c2p == 0.0 {
        0.0
    } else if (h2p - h1p).abs() <= 180.0 {
        h2p - h1p
    } else if h2p - h1p > 180.0 {
        h2p - h1p - 360.0
    } else {
        h2p - h1p + 360.0
    };
    let d_h_cap = 2.0 * (c1p * c2p).sqrt() * (dhp * 0.5).to_radians().sin();

    let l_bar_p = 0.5 * (lab1.l + lab2.l);
    let c_bar_p = 0.5 * (c1p + c2p);
    let h_bar_p = if c1p * c2p == 0.0 {
        h1p + h2p
    } else if (h1p - h2p).abs() <= 180.0 {
        0.5 * (h1p + h2p)
    } else if h1p + h2p < 360.0 {
        0.5 * (h1p + h2p + 360.0)
    } else {
        0.5 * (h1p + h2p - 360.0)
    };

    let t = 1.0 - 0.17 * (h_bar_p - 30.0).to_radians().cos()
        + 0.24 * (2.0 * h_bar_p).to_radians().cos()
        + 0.32 * (3.0 * h_bar_p + 6.0).to_radians().cos()
        - 0.20 * (4.0 * h_bar_p - 63.0).to_radians().cos();

    let d_theta = 30.0 * (-((h_bar_p - 275.0) / 25.0).powi(2)).exp();
    let c_bar_p7 = c_bar_p.powi(7);
    let r_c = 2.0 * (c_bar_p7 / (c_bar_p7 + 25.0f64.powi(7))).sqrt();
    let l50 = (l_bar_p - 50.0).powi(2);
    let s_l = 1.0 + (0.015 * l50) / (20.0 + l50).sqrt();
    let s_c = 1.0 + 0.045 * c_bar_p;
    let s_h = 1.0 + 0.015 * c_bar_p * t;
    let r_t = -(2.0 * d_theta).to_radians().sin() * r_c;

    let term_l = dlp / s_l;
    let term_c = dcp / s_c;
    let term_h = d_h_cap / s_h;
    (term_l * term_l + term_c * term_c + term_h * term_h + r_t * term_c * term_h)
        .max(0.0)
        .sqrt()
}

/// Converts sRGB to OKLab perceptual coordinates.
pub fn rgb_to_oklab(c: RgbColor) -> OkLab {
    let r = srgb_to_lin(c.r);
    let g = srgb_to_lin(c.g);
    let b = srgb_to_lin(c.b);
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    OkLab {
        l: 0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
        a: 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
        b: 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s,
    }
}

/// Converts OKLab back to sRGB.
pub fn oklab_to_rgb(ok: OkLab) -> RgbColor {
    let l_ = ok.l + 0.3963377774 * ok.a + 0.2158037573 * ok.b;
    let m_ = ok.l - 0.1055613458 * ok.a - 0.0638541728 * ok.b;
    let s_ = ok.l - 0.0894841775 * ok.a - 1.2914855480 * ok.b;
    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;
    RgbColor {
        r: lin_to_srgb(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s),
        g: lin_to_srgb(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s),
        b: lin_to_srgb(-0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s),
    }
}

/// Perceptually uniform OKLab interpolation between two sRGB colors.
pub fn lerp_oklab(c0: RgbColor, c1: RgbColor, t: f64) -> RgbColor {
    let tc = t.clamp(0.0, 1.0);
    let a = rgb_to_oklab(c0);
    let b = rgb_to_oklab(c1);
    oklab_to_rgb(OkLab {
        l: a.l + (b.l - a.l) * tc,
        a: a.a + (b.a - a.a) * tc,
        b: a.b + (b.b - a.b) * tc,
    })
}

/// Relative luminance per WCAG 2.1 (`0.0` = pure black, `1.0` = pure white).
#[inline]
pub fn wcag_relative_luminance(c: RgbColor) -> f64 {
    0.2126 * srgb_to_lin(c.r) + 0.7152 * srgb_to_lin(c.g) + 0.0722 * srgb_to_lin(c.b)
}

/// WCAG 2.1 contrast ratio in `[1.0, 21.0]`.
#[inline]
pub fn wcag_contrast_ratio(fg: RgbColor, bg: RgbColor) -> f64 {
    let l1 = wcag_relative_luminance(fg);
    let l2 = wcag_relative_luminance(bg);
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

/// Selects the highest-contrast text color (`tx1` vs `bg1` or `lt1` vs `dk1`) against `surface_bg`
/// using the active slide theme palette and color map.
pub fn resolve_accessible_theme_text_color(
    surface_bg: RgbColor,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> RgbColor {
    let dark = theme
        .resolve_slot("dk1", color_map)
        .unwrap_or(RgbColor::BLACK);
    let light = theme
        .resolve_slot("lt1", color_map)
        .unwrap_or(RgbColor::WHITE);
    if wcag_contrast_ratio(light, surface_bg) >= wcag_contrast_ratio(dark, surface_bg) {
        light
    } else {
        dark
    }
}

/// Builds a standard ECMA-376 slide color-map (`bg1=lt1, tx1=dk1, bg2=lt2, tx2=dk2, accent1..6`).
pub fn default_ooxml_color_map() -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for (k, v) in [
        ("bg1", "lt1"),
        ("tx1", "dk1"),
        ("bg2", "lt2"),
        ("tx2", "dk2"),
        ("accent1", "accent1"),
        ("accent2", "accent2"),
        ("accent3", "accent3"),
        ("accent4", "accent4"),
        ("accent5", "accent5"),
        ("accent6", "accent6"),
        ("hlink", "hlink"),
        ("folHlink", "folHlink"),
    ] {
        m.insert(k.to_string(), v.to_string());
    }
    m
}

/// Builds a dark-theme inverted ECMA-376 color-map override (`bg1=dk1, tx1=lt1, bg2=dk2, tx2=lt2`).
pub fn dark_inverted_color_map() -> BTreeMap<String, String> {
    let mut m = default_ooxml_color_map();
    m.insert("bg1".to_string(), "dk1".to_string());
    m.insert("tx1".to_string(), "lt1".to_string());
    m.insert("bg2".to_string(), "dk2".to_string());
    m.insert("tx2".to_string(), "lt2".to_string());
    m
}

/// Generates a harmonious N-color accent ramp in OKLab space anchored at `base_accent`.
pub fn generate_harmonious_accent_palette(base_accent: RgbColor, count: usize) -> Vec<RgbColor> {
    let n = count.max(1);
    let ok = rgb_to_oklab(base_accent);
    let chroma = ok.a.hypot(ok.b).max(0.08);
    let base_hue = ok.b.atan2(ok.a);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let hue = base_hue + (2.0 * PI * (i as f64)) / (n as f64);
        out.push(oklab_to_rgb(OkLab {
            l: ok.l.clamp(0.45, 0.72),
            a: chroma * hue.cos(),
            b: chroma * hue.sin(),
        }));
    }
    out
}
