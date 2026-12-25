//! Pure-Rust OpenType Variable Font (`fvar` / `avar` / `gvar`) Engine & Subpixel LCD
//! ClearType RGB Filter (`pptx5-layout`):
//! - `fvar` design-axis table parser (`wght`, `wdth`, `ital`, `slnt`, `opsz`)
//! - `avar` piecewise-linear axis normalization (F2Dot14 fixed-point math)
//! - Variable glyph tuple scalar calculation & IUP (Interpolation of Untouched Points)
//! - 3x horizontal subpixel LCD FIR filter (5-tap Gibson/ClearType color-fringe-free weights)

#[inline]
fn read_be_u16(data: &[u8], off: usize) -> Option<u16> {
    let s = data.get(off..off + 2)?;
    Some(u16::from_be_bytes([s[0], s[1]]))
}

#[inline]
fn read_be_i16(data: &[u8], off: usize) -> Option<i16> {
    let s = data.get(off..off + 2)?;
    Some(i16::from_be_bytes([s[0], s[1]]))
}

#[inline]
fn read_be_i32(data: &[u8], off: usize) -> Option<i32> {
    let s = data.get(off..off + 4)?;
    Some(i32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

#[inline]
fn fixed_16_16_to_f64(raw: i32) -> f64 {
    (raw as f64) / 65_536.0
}

#[inline]
pub fn f2dot14_to_f64(raw: i16) -> f64 {
    (raw as f64) / 16_384.0
}

/// Single OpenType `fvar` design variation axis (e.g. `wght` 100..900 default 400).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VariationAxis {
    pub tag: [u8; 4],
    pub min_value: f64,
    pub default_value: f64,
    pub max_value: f64,
    pub flags: u16,
    pub name_id: u16,
}

impl VariationAxis {
    pub fn tag_str(&self) -> String {
        String::from_utf8_lossy(&self.tag).into_owned()
    }

    /// Normalizes a user design-space value into `[-1.0, 1.0]` per OpenType `fvar` specification.
    pub fn normalize_value(&self, user_val: f64) -> f64 {
        let clamped = user_val.clamp(self.min_value, self.max_value);
        if (clamped - self.default_value).abs() < 1e-9 {
            return 0.0;
        }
        if clamped < self.default_value {
            let span = self.default_value - self.min_value;
            if span <= 1e-9 {
                0.0
            } else {
                -((self.default_value - clamped) / span).clamp(0.0, 1.0)
            }
        } else {
            let span = self.max_value - self.default_value;
            if span <= 1e-9 {
                0.0
            } else {
                ((clamped - self.default_value) / span).clamp(0.0, 1.0)
            }
        }
    }
}

/// Parsed OpenType `fvar` table.
#[derive(Debug, Clone, Default)]
pub struct FvarTable {
    pub axes: Vec<VariationAxis>,
}

impl FvarTable {
    pub fn parse(data: &[u8]) -> Option<Self> {
        if data.len() < 16 {
            return None;
        }
        let major = read_be_u16(data, 0)?;
        if major != 1 {
            return None;
        }
        let axes_offset = read_be_u16(data, 4)? as usize;
        let axis_count = read_be_u16(data, 8)? as usize;
        let axis_size = read_be_u16(data, 10)? as usize;
        if axis_size < 20 || axis_count > 64 {
            return None;
        }
        let mut axes = Vec::with_capacity(axis_count);
        for i in 0..axis_count {
            let off = axes_offset.checked_add(i.checked_mul(axis_size)?)?;
            if off + 20 > data.len() {
                break;
            }
            let tag = [data[off], data[off + 1], data[off + 2], data[off + 3]];
            let min_value = fixed_16_16_to_f64(read_be_i32(data, off + 4)?);
            let default_value = fixed_16_16_to_f64(read_be_i32(data, off + 8)?);
            let max_value = fixed_16_16_to_f64(read_be_i32(data, off + 12)?);
            let flags = read_be_u16(data, off + 16)?;
            let name_id = read_be_u16(data, off + 18)?;
            axes.push(VariationAxis {
                tag,
                min_value,
                default_value,
                max_value,
                flags,
                name_id,
            });
        }
        Some(Self { axes })
    }

    /// Normalizes a map of `(tag, value)` user coordinates into normalized `[-1.0, 1.0]` axis coords.
    pub fn normalize_coords(
        &self,
        user_axes: &[([u8; 4], f64)],
        avar: Option<&AvarTable>,
    ) -> Vec<f64> {
        self.axes
            .iter()
            .enumerate()
            .map(|(idx, axis)| {
                let user_v = user_axes
                    .iter()
                    .find(|&&(t, _)| t == axis.tag)
                    .map(|&(_, v)| v)
                    .unwrap_or(axis.default_value);
                let mut norm = axis.normalize_value(user_v);
                if let Some(av) = avar {
                    if let Some(seg) = av.axis_maps.get(idx) {
                        norm = seg.map_coord(norm);
                    }
                }
                norm.clamp(-1.0, 1.0)
            })
            .collect()
    }
}

/// Piecewise-linear axis mapping segment from OpenType `avar`.
#[derive(Debug, Clone, Default)]
pub struct AvarSegmentMap {
    pub pairs: Vec<(f64, f64)>,
}

impl AvarSegmentMap {
    pub fn map_coord(&self, v: f64) -> f64 {
        if self.pairs.len() < 2 {
            return v;
        }
        if v <= self.pairs[0].0 {
            return self.pairs[0].1;
        }
        if let Some(&last) = self.pairs.last() {
            if v >= last.0 {
                return last.1;
            }
        }
        for w in self.pairs.windows(2) {
            let (x0, y0) = w[0];
            let (x1, y1) = w[1];
            if v >= x0 && v <= x1 {
                let span = x1 - x0;
                if span <= 1e-9 {
                    return y1;
                }
                let t = (v - x0) / span;
                return y0 + (y1 - y0) * t;
            }
        }
        v
    }
}

/// Parsed OpenType `avar` table.
#[derive(Debug, Clone, Default)]
pub struct AvarTable {
    pub axis_maps: Vec<AvarSegmentMap>,
}

impl AvarTable {
    pub fn parse(data: &[u8]) -> Option<Self> {
        if data.len() < 8 {
            return None;
        }
        let major = read_be_u16(data, 0)?;
        if major != 1 {
            return None;
        }
        let axis_count = read_be_u16(data, 6)? as usize;
        if axis_count > 64 {
            return None;
        }
        let mut cur = 8usize;
        let mut axis_maps = Vec::with_capacity(axis_count);
        for _ in 0..axis_count {
            let pair_count = read_be_u16(data, cur)? as usize;
            cur += 2;
            let mut pairs = Vec::with_capacity(pair_count);
            for _ in 0..pair_count {
                let from = f2dot14_to_f64(read_be_i16(data, cur)?);
                let to = f2dot14_to_f64(read_be_i16(data, cur + 2)?);
                cur += 4;
                pairs.push((from, to));
            }
            axis_maps.push(AvarSegmentMap { pairs });
        }
        Some(Self { axis_maps })
    }
}

/// Evaluates OpenType Variation Store / `gvar` tuple region scalar in `[0.0, 1.0]` for normalized
/// coordinates `coords` given `(region_start, region_peak, region_end)` per axis.
pub fn compute_variation_tuple_scalar(
    coords: &[f64],
    starts: &[f64],
    peaks: &[f64],
    ends: &[f64],
) -> f64 {
    let mut scalar = 1.0f64;
    let n = coords.len().min(peaks.len());
    for i in 0..n {
        let peak = peaks[i];
        if peak.abs() < 1e-9 {
            continue;
        }
        let coord = coords[i];
        let start = starts.get(i).copied().unwrap_or_else(|| peak.min(0.0));
        let end = ends.get(i).copied().unwrap_or_else(|| peak.max(0.0));
        if coord < start || coord > end {
            return 0.0;
        }
        if (coord - peak).abs() < 1e-9 {
            continue;
        }
        if coord < peak {
            let denom = peak - start;
            if denom > 1e-9 {
                scalar *= (coord - start) / denom;
            }
        } else {
            let denom = end - peak;
            if denom > 1e-9 {
                scalar *= (end - coord) / denom;
            }
        }
    }
    scalar.clamp(0.0, 1.0)
}

/// OpenType `gvar` IUP (Interpolation of Untouched Points) for a single closed glyph contour.
/// Given original contour points `orig`, sparse deltas `deltas`, and `touched` bitflags,
/// interpolates missing deltas for untouched points along each axis per the OpenType `gvar` spec.
pub fn apply_gvar_iup_contour(orig: &[(f64, f64)], deltas: &mut [(f64, f64)], touched: &[bool]) {
    let n = orig.len().min(deltas.len()).min(touched.len());
    if n < 2 {
        return;
    }
    let touched_indices: Vec<usize> = (0..n).filter(|&i| touched[i]).collect();
    if touched_indices.is_empty() {
        return;
    }
    if touched_indices.len() == 1 {
        let d = deltas[touched_indices[0]];
        for i in 0..n {
            if !touched[i] {
                deltas[i] = d;
            }
        }
        return;
    }

    let interp_axis = |p: f64, p1: f64, p2: f64, d1: f64, d2: f64| -> f64 {
        let (lo_p, hi_p, lo_d, hi_d) = if p1 <= p2 {
            (p1, p2, d1, d2)
        } else {
            (p2, p1, d2, d1)
        };
        if p <= lo_p {
            lo_d
        } else if p >= hi_p {
            hi_d
        } else {
            let span = hi_p - lo_p;
            if span <= 1e-9 {
                lo_d
            } else {
                lo_d + (hi_d - lo_d) * ((p - lo_p) / span)
            }
        }
    };

    let m = touched_indices.len();
    for k in 0..m {
        let i1 = touched_indices[k];
        let i2 = touched_indices[(k + 1) % m];
        let mut cur = (i1 + 1) % n;
        while cur != i2 {
            if !touched[cur] {
                let dx = interp_axis(
                    orig[cur].0,
                    orig[i1].0,
                    orig[i2].0,
                    deltas[i1].0,
                    deltas[i2].0,
                );
                let dy = interp_axis(
                    orig[cur].1,
                    orig[i1].1,
                    orig[i2].1,
                    deltas[i1].1,
                    deltas[i2].1,
                );
                deltas[cur] = (dx, dy);
            }
            cur = (cur + 1) % n;
        }
    }
}

/// 5-tap color-fringe-free LCD subpixel FIR filter (Gibson weights `[1/9, 2/9, 3/9, 2/9, 1/9]`)
/// converting a 3x horizontally oversampled monochrome glyph coverage row (`3 * width`) into
/// per-pixel `[R, G, B]` subpixel alpha coverages (`width`).
pub fn filter_lcd_subpixel_row(oversampled_3x: &[u8]) -> Vec<[u8; 3]> {
    let sub_len = oversampled_3x.len();
    let px_width = sub_len / 3;
    if px_width == 0 {
        return Vec::new();
    }
    let sample = |idx: isize| -> u32 {
        if idx < 0 || idx >= sub_len as isize {
            0
        } else {
            oversampled_3x[idx as usize] as u32
        }
    };
    let mut out = Vec::with_capacity(px_width);
    for x in 0..px_width {
        let base = (x * 3) as isize;
        let mut rgb = [0u8; 3];
        for ch in 0..3isize {
            let c = base + ch;
            let acc = sample(c - 2)
                + 2 * sample(c - 1)
                + 3 * sample(c)
                + 2 * sample(c + 1)
                + sample(c + 2);
            rgb[ch as usize] = ((acc + 4) / 9).min(255) as u8;
        }
        out.push(rgb);
    }
    out
}
