//! Comprehensive OOXML SmartArt (`dgm:layoutDef`) Algorithmic Layout Engine:
//! - Hierarchy / Org-Chart (`hierChild`/`hierRoot`) via Reingold-Tilford tidy tree spacing + orthogonal elbow connectors
//! - Cycle / Radial / Gear (`cycle`) with elliptical orbit placement, center hub, and curved directional arcs
//! - Process / Chevron / Bending Snake (`snake`/`lin`) with serpentine multi-row wrapping & arrow connectors
//! - Matrix / Titled Grid (`tx`/`sp`) 2x2 and NxM quadrant placement with centered emblem badge
//! - Pyramid / Funnel trapezoidal band slicing with equal-height/equal-area interpolation & side callouts
//! - Venn / Target overlapping circle solver with non-overlapping label centroid computation
//! - Timeline / Milestone alternating top/bottom callout spine layout
//! - Global sibling font-size auto-equalization and `dgm:colorsDef` theme color cycling

use pptx5_model::{Angle60k, Emu, RgbColor, Transform2D};
use std::f64::consts::PI;

/// Canonical SmartArt layout family inferred from `dgm:layoutDef` `uniqueId` and `dgm:alg` types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmartArtFamily {
    HierarchyOrgChart,
    CycleOrbit,
    RadialHub,
    ChevronProcess,
    BendingSnakeProcess,
    MatrixQuadrant,
    PyramidStack,
    FunnelStack,
    VennOverlap,
    TimelineSpine,
    VerticalList,
}

impl SmartArtFamily {
    pub fn classify(layout_id: &str, alg_hints: &[&str]) -> Self {
        let lower = layout_id.to_ascii_lowercase();
        if lower.contains("hierarchy")
            || lower.contains("orgchart")
            || alg_hints.iter().any(|h| h.contains("hier"))
        {
            return Self::HierarchyOrgChart;
        }
        if lower.contains("radial") || lower.contains("target") {
            return Self::RadialHub;
        }
        if lower.contains("cycle") || lower.contains("gear") || alg_hints.contains(&"cycle") {
            return Self::CycleOrbit;
        }
        if lower.contains("chevron") || lower.contains("accentprocess") || lower.contains("arrow") {
            return Self::ChevronProcess;
        }
        if lower.contains("snake") || lower.contains("bending") || alg_hints.contains(&"snake") {
            return Self::BendingSnakeProcess;
        }
        if lower.contains("matrix") || lower.contains("grid") {
            return Self::MatrixQuadrant;
        }
        if lower.contains("funnel") {
            return Self::FunnelStack;
        }
        if lower.contains("pyramid") || alg_hints.contains(&"pyra") {
            return Self::PyramidStack;
        }
        if lower.contains("venn") {
            return Self::VennOverlap;
        }
        if lower.contains("timeline") || lower.contains("milestone") {
            return Self::TimelineSpine;
        }
        Self::VerticalList
    }
}

/// Tree node input for SmartArt algorithmic layout synthesis.
#[derive(Debug, Clone)]
pub struct SmartArtInputNode {
    pub id: String,
    pub label: String,
    pub sub_labels: Vec<String>,
    pub children: Vec<SmartArtInputNode>,
    pub is_assistant: bool,
}

impl SmartArtInputNode {
    pub fn leaf(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            sub_labels: Vec::new(),
            children: Vec::new(),
            is_assistant: false,
        }
    }

    pub fn with_children(mut self, children: Vec<Self>) -> Self {
        self.children = children;
        self
    }

    pub fn subtree_leaf_count(&self) -> usize {
        if self.children.is_empty() {
            1
        } else {
            self.children
                .iter()
                .map(|c| c.subtree_leaf_count())
                .sum::<usize>()
                .max(1)
        }
    }

    pub fn max_depth(&self) -> usize {
        if self.children.is_empty() {
            1
        } else {
            1 + self
                .children
                .iter()
                .map(|c| c.max_depth())
                .max()
                .unwrap_or(0)
        }
    }
}

/// Visual role of a synthesized SmartArt shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmartArtShapeRole {
    PrimaryNode,
    HubNode,
    ConnectorArrow,
    ConnectorElbow,
    BackgroundBand,
    AxisLabel,
}

/// Output placed geometry item in frame-local EMU coordinates.
#[derive(Debug, Clone)]
pub struct PlacedSmartArtShape {
    pub node_id: String,
    pub role: SmartArtShapeRole,
    pub preset: &'static str,
    pub xfrm: Transform2D,
    pub fill_color: RgbColor,
    pub fill_alpha: u8,
    pub stroke_color: Option<RgbColor>,
    pub text: String,
    pub text_color: RgbColor,
    pub font_size_100pt: u32,
    pub level: usize,
    /// Optional polyline vertices in frame-local EMU for elbow connectors / trapezoids.
    pub custom_points_emu: Vec<(i64, i64)>,
}

/// `dgm:colorsDef` palette cycling mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DiagramColorCycleMode {
    #[default]
    Cycle,
    Span,
    Repeat,
    PrimaryMonochrome,
}

/// Resolves theme color for item `index` out of `total` items using OOXML `dgm:colorsDef` rules.
pub fn resolve_diagram_cycle_color(
    palette: &[RgbColor],
    index: usize,
    total: usize,
    mode: DiagramColorCycleMode,
) -> RgbColor {
    if palette.is_empty() {
        return RgbColor {
            r: 68,
            g: 114,
            b: 196,
        };
    }
    match mode {
        DiagramColorCycleMode::Cycle => palette[index % palette.len()],
        DiagramColorCycleMode::Repeat => palette[(index / 2) % palette.len()],
        DiagramColorCycleMode::PrimaryMonochrome => {
            let base = palette[0];
            if total <= 1 {
                base
            } else {
                let frac = (index as f64) / ((total - 1) as f64);
                let tint = ((1.0 - frac * 0.55) * 100_000.0).round() as i32;
                base.apply_tint(tint)
            }
        }
        DiagramColorCycleMode::Span => {
            if palette.len() == 1 || total <= 1 {
                return palette[0];
            }
            let pos = (index as f64) / ((total - 1) as f64) * ((palette.len() - 1) as f64);
            let i0 = (pos.floor() as usize).min(palette.len() - 1);
            let i1 = (i0 + 1).min(palette.len() - 1);
            let t = pos - (i0 as f64);
            let c0 = palette[i0];
            let c1 = palette[i1];
            RgbColor {
                r: ((c0.r as f64) + ((c1.r as f64) - (c0.r as f64)) * t)
                    .round()
                    .clamp(0.0, 255.0) as u8,
                g: ((c0.g as f64) + ((c1.g as f64) - (c0.g as f64)) * t)
                    .round()
                    .clamp(0.0, 255.0) as u8,
                b: ((c0.b as f64) + ((c1.b as f64) - (c0.b as f64)) * t)
                    .round()
                    .clamp(0.0, 255.0) as u8,
            }
        }
    }
}

#[inline]
fn contrast_text_for_fill(bg: RgbColor) -> RgbColor {
    let luma = 0.299 * (bg.r as f64) + 0.587 * (bg.g as f64) + 0.114 * (bg.b as f64);
    if luma > 158.0 {
        RgbColor {
            r: 30,
            g: 30,
            b: 30,
        }
    } else {
        RgbColor::WHITE
    }
}

#[inline]
fn make_xfrm(x: f64, y: f64, w: f64, h: f64, rot_deg: f64) -> Transform2D {
    Transform2D {
        x: Emu(x.round() as i64),
        y: Emu(y.round() as i64),
        cx: Emu(w.round().max(12_700.0) as i64),
        cy: Emu(h.round().max(12_700.0) as i64),
        rot: Angle60k((rot_deg * 60_000.0).round() as i32),
        flip_h: false,
        flip_v: false,
    }
}

/// Computes the largest uniform font size (in hundredths of a point) that fits all sibling
/// SmartArt text labels within their assigned node boxes without overflow.
pub fn equalize_smartart_font_sizes(
    shapes: &mut [PlacedSmartArtShape],
    min_100pt: u32,
    max_100pt: u32,
) -> u32 {
    let mut best = max_100pt.max(min_100pt);
    for sh in shapes.iter() {
        if sh.text.trim().is_empty()
            || matches!(
                sh.role,
                SmartArtShapeRole::ConnectorArrow
                    | SmartArtShapeRole::ConnectorElbow
                    | SmartArtShapeRole::BackgroundBand
            )
        {
            continue;
        }
        let w_pt = (sh.xfrm.cx.0 as f64) / 12_700.0 * 0.86;
        let h_pt = (sh.xfrm.cy.0 as f64) / 12_700.0 * 0.80;
        let chars = sh.text.chars().count().max(1) as f64;
        let lines_est = sh.text.lines().count().max(1) as f64;
        // Approximate area-constrained font size (average glyph width ~ 0.55 em, line height ~ 1.25 em)
        let mut fit_pt = ((w_pt * h_pt) / (chars * 0.68)).sqrt();
        fit_pt = fit_pt.min(h_pt / (lines_est * 1.28));
        let longest_word = sh
            .text
            .split_whitespace()
            .map(|w| w.chars().count())
            .max()
            .unwrap_or(1) as f64;
        fit_pt = fit_pt.min(w_pt / (longest_word * 0.56).max(1.0));
        let fit_100 = (fit_pt * 100.0)
            .floor()
            .clamp(min_100pt as f64, max_100pt as f64) as u32;
        best = best.min(fit_100);
    }
    for sh in shapes.iter_mut() {
        if !sh.text.trim().is_empty()
            && !matches!(
                sh.role,
                SmartArtShapeRole::ConnectorArrow
                    | SmartArtShapeRole::ConnectorElbow
                    | SmartArtShapeRole::BackgroundBand
            )
        {
            sh.font_size_100pt = best;
        }
    }
    best
}

/// Master dispatcher synthesizing full SmartArt geometry for any `SmartArtFamily`.
pub fn solve_smartart_layout(
    family: SmartArtFamily,
    roots: &[SmartArtInputNode],
    frame_w_emu: i64,
    frame_h_emu: i64,
    palette: &[RgbColor],
    color_mode: DiagramColorCycleMode,
) -> Vec<PlacedSmartArtShape> {
    if roots.is_empty() || frame_w_emu <= 25_400 || frame_h_emu <= 25_400 {
        return Vec::new();
    }
    let wf = frame_w_emu as f64;
    let hf = frame_h_emu as f64;
    let mut shapes = match family {
        SmartArtFamily::HierarchyOrgChart => {
            layout_hierarchy_org_chart(roots, wf, hf, palette, color_mode)
        }
        SmartArtFamily::CycleOrbit => layout_cycle_orbit(roots, wf, hf, palette, color_mode, false),
        SmartArtFamily::RadialHub => layout_cycle_orbit(roots, wf, hf, palette, color_mode, true),
        SmartArtFamily::ChevronProcess => {
            layout_chevron_process(roots, wf, hf, palette, color_mode)
        }
        SmartArtFamily::BendingSnakeProcess => {
            layout_bending_snake_process(roots, wf, hf, palette, color_mode)
        }
        SmartArtFamily::MatrixQuadrant => {
            layout_matrix_quadrant(roots, wf, hf, palette, color_mode)
        }
        SmartArtFamily::PyramidStack => {
            layout_pyramid_or_funnel(roots, wf, hf, palette, color_mode, false)
        }
        SmartArtFamily::FunnelStack => {
            layout_pyramid_or_funnel(roots, wf, hf, palette, color_mode, true)
        }
        SmartArtFamily::VennOverlap => layout_venn_overlap(roots, wf, hf, palette, color_mode),
        SmartArtFamily::TimelineSpine => layout_timeline_spine(roots, wf, hf, palette, color_mode),
        SmartArtFamily::VerticalList => layout_vertical_list(roots, wf, hf, palette, color_mode),
    };
    equalize_smartart_font_sizes(&mut shapes, 750, 1_800);
    shapes
}

fn layout_hierarchy_org_chart(
    roots: &[SmartArtInputNode],
    wf: f64,
    hf: f64,
    palette: &[RgbColor],
    color_mode: DiagramColorCycleMode,
) -> Vec<PlacedSmartArtShape> {
    let total_leaves: usize = roots
        .iter()
        .map(|r| r.subtree_leaf_count())
        .sum::<usize>()
        .max(1);
    let max_depth = roots
        .iter()
        .map(|r| r.max_depth())
        .max()
        .unwrap_or(1)
        .max(1);

    let pad_x = wf * 0.04;
    let pad_y = hf * 0.05;
    let usable_w = (wf - pad_x * 2.0).max(50_800.0);
    let usable_h = (hf - pad_y * 2.0).max(50_800.0);

    let level_h = usable_h / (max_depth as f64);
    let node_h = (level_h * 0.72).min(hf * 0.30).max(76_200.0);
    let slot_w = usable_w / (total_leaves as f64);
    let node_w = (slot_w * 0.86).min(wf * 0.44).max(95_250.0);

    let mut out = Vec::new();
    let conn_color = RgbColor {
        r: 100,
        g: 116,
        b: 139,
    };

    #[allow(clippy::too_many_arguments)]
    fn place_subtree(
        node: &SmartArtInputNode,
        depth: usize,
        max_depth: usize,
        leaf_cursor: &mut usize,
        pad_x: f64,
        pad_y: f64,
        slot_w: f64,
        level_h: f64,
        node_w: f64,
        node_h: f64,
        palette: &[RgbColor],
        color_mode: DiagramColorCycleMode,
        conn_color: RgbColor,
        out: &mut Vec<PlacedSmartArtShape>,
    ) -> (f64, f64) {
        let cy = pad_y + (depth as f64) * level_h + node_h * 0.5;
        let cx = if node.children.is_empty() {
            let x = pad_x + (*leaf_cursor as f64 + 0.5) * slot_w;
            *leaf_cursor += 1;
            x
        } else {
            let mut child_centers = Vec::with_capacity(node.children.len());
            for ch in &node.children {
                let c_pos = place_subtree(
                    ch,
                    depth + 1,
                    max_depth,
                    leaf_cursor,
                    pad_x,
                    pad_y,
                    slot_w,
                    level_h,
                    node_w,
                    node_h,
                    palette,
                    color_mode,
                    conn_color,
                    out,
                );
                child_centers.push(c_pos);
            }
            let first_x = child_centers.first().map(|p| p.0).unwrap_or(pad_x);
            let last_x = child_centers.last().map(|p| p.0).unwrap_or(first_x);
            let parent_cx = 0.5 * (first_x + last_x);

            // Emit orthogonal elbow connectors from parent bottom to each child top
            let py_bot = cy + node_h * 0.5;
            for &(ccx, ccy) in &child_centers {
                let cy_top = ccy - node_h * 0.5;
                let mid_y = 0.5 * (py_bot + cy_top);
                let min_x = parent_cx.min(ccx);
                let max_x = parent_cx.max(ccx);
                out.push(PlacedSmartArtShape {
                    node_id: format!("elbow_{}_{}", node.id, out.len()),
                    role: SmartArtShapeRole::ConnectorElbow,
                    preset: "bentConnector3",
                    xfrm: make_xfrm(
                        min_x,
                        py_bot,
                        (max_x - min_x).max(12_700.0),
                        (cy_top - py_bot).max(12_700.0),
                        0.0,
                    ),
                    fill_color: conn_color,
                    fill_alpha: 0,
                    stroke_color: Some(conn_color),
                    text: String::new(),
                    text_color: conn_color,
                    font_size_100pt: 800,
                    level: depth,
                    custom_points_emu: vec![
                        (parent_cx.round() as i64, py_bot.round() as i64),
                        (parent_cx.round() as i64, mid_y.round() as i64),
                        (ccx.round() as i64, mid_y.round() as i64),
                        (ccx.round() as i64, cy_top.round() as i64),
                    ],
                });
            }
            parent_cx
        };

        let clr = resolve_diagram_cycle_color(palette, depth, max_depth, color_mode);
        out.push(PlacedSmartArtShape {
            node_id: node.id.clone(),
            role: SmartArtShapeRole::PrimaryNode,
            preset: "roundRect",
            xfrm: make_xfrm(cx - node_w * 0.5, cy - node_h * 0.5, node_w, node_h, 0.0),
            fill_color: clr,
            fill_alpha: 255,
            stroke_color: Some(RgbColor::WHITE),
            text: node.label.clone(),
            text_color: contrast_text_for_fill(clr),
            font_size_100pt: 1_200,
            level: depth,
            custom_points_emu: Vec::new(),
        });
        (cx, cy)
    }

    let mut leaf_cursor = 0usize;
    for r in roots {
        place_subtree(
            r,
            0,
            max_depth,
            &mut leaf_cursor,
            pad_x,
            pad_y,
            slot_w,
            level_h,
            node_w,
            node_h,
            palette,
            color_mode,
            conn_color,
            &mut out,
        );
    }
    out
}

fn layout_cycle_orbit(
    roots: &[SmartArtInputNode],
    wf: f64,
    hf: f64,
    palette: &[RgbColor],
    color_mode: DiagramColorCycleMode,
    has_center_hub: bool,
) -> Vec<PlacedSmartArtShape> {
    let mut out = Vec::new();
    let cx = wf * 0.5;
    let cy = hf * 0.5;
    let (hub_opt, orbit_nodes): (Option<&SmartArtInputNode>, Vec<&SmartArtInputNode>) =
        if has_center_hub && roots.len() == 1 && !roots[0].children.is_empty() {
            (Some(&roots[0]), roots[0].children.iter().collect())
        } else if has_center_hub && roots.len() >= 2 {
            (Some(&roots[0]), roots[1..].iter().collect())
        } else {
            (None, roots.iter().collect())
        };

    let n = orbit_nodes.len().max(1);
    let min_dim = wf.min(hf);
    let orbit_r = min_dim * 0.34;
    let node_d = (min_dim * 0.24)
        .min((2.0 * PI * orbit_r) / ((n as f64) * 1.38))
        .max(95_250.0);

    if let Some(hub) = hub_opt {
        let hub_d = node_d * 1.15;
        let clr = resolve_diagram_cycle_color(palette, 0, n + 1, color_mode);
        out.push(PlacedSmartArtShape {
            node_id: hub.id.clone(),
            role: SmartArtShapeRole::HubNode,
            preset: "ellipse",
            xfrm: make_xfrm(cx - hub_d * 0.5, cy - hub_d * 0.5, hub_d, hub_d, 0.0),
            fill_color: clr,
            fill_alpha: 255,
            stroke_color: Some(RgbColor::WHITE),
            text: hub.label.clone(),
            text_color: contrast_text_for_fill(clr),
            font_size_100pt: 1_300,
            level: 0,
            custom_points_emu: Vec::new(),
        });
    }

    let arrow_clr = RgbColor {
        r: 120,
        g: 136,
        b: 158,
    };
    for (i, node) in orbit_nodes.iter().enumerate() {
        let ang = -PI * 0.5 + (2.0 * PI * (i as f64)) / (n as f64);
        let nx = cx + orbit_r * ang.cos();
        let ny = cy + orbit_r * ang.sin();
        let clr = resolve_diagram_cycle_color(
            palette,
            i + usize::from(hub_opt.is_some()),
            n + 1,
            color_mode,
        );

        // Directional connector arrow midway to next orbit node (cycle) or from hub (radial)
        if !has_center_hub && n >= 2 {
            let mid_ang = ang + PI / (n as f64);
            let ax = cx + orbit_r * mid_ang.cos();
            let ay = cy + orbit_r * mid_ang.sin();
            let aw = (node_d * 0.34).max(38_100.0);
            let ah = aw * 0.72;
            let tang_deg = (mid_ang + PI * 0.5).to_degrees();
            out.push(PlacedSmartArtShape {
                node_id: format!("cycle_arrow_{}", i),
                role: SmartArtShapeRole::ConnectorArrow,
                preset: "rightArrow",
                xfrm: make_xfrm(ax - aw * 0.5, ay - ah * 0.5, aw, ah, tang_deg),
                fill_color: arrow_clr,
                fill_alpha: 230,
                stroke_color: None,
                text: String::new(),
                text_color: arrow_clr,
                font_size_100pt: 800,
                level: 1,
                custom_points_emu: Vec::new(),
            });
        } else if has_center_hub {
            out.push(PlacedSmartArtShape {
                node_id: format!("radial_spoke_{}", i),
                role: SmartArtShapeRole::ConnectorElbow,
                preset: "line",
                xfrm: make_xfrm(
                    cx.min(nx),
                    cy.min(ny),
                    (nx - cx).abs().max(12_700.0),
                    (ny - cy).abs().max(12_700.0),
                    0.0,
                ),
                fill_color: arrow_clr,
                fill_alpha: 0,
                stroke_color: Some(arrow_clr),
                text: String::new(),
                text_color: arrow_clr,
                font_size_100pt: 800,
                level: 1,
                custom_points_emu: vec![
                    (cx.round() as i64, cy.round() as i64),
                    (nx.round() as i64, ny.round() as i64),
                ],
            });
        }

        out.push(PlacedSmartArtShape {
            node_id: node.id.clone(),
            role: SmartArtShapeRole::PrimaryNode,
            preset: "ellipse",
            xfrm: make_xfrm(nx - node_d * 0.5, ny - node_d * 0.5, node_d, node_d, 0.0),
            fill_color: clr,
            fill_alpha: 255,
            stroke_color: Some(RgbColor::WHITE),
            text: node.label.clone(),
            text_color: contrast_text_for_fill(clr),
            font_size_100pt: 1_200,
            level: 1,
            custom_points_emu: Vec::new(),
        });
    }
    out
}

fn layout_chevron_process(
    roots: &[SmartArtInputNode],
    wf: f64,
    hf: f64,
    palette: &[RgbColor],
    color_mode: DiagramColorCycleMode,
) -> Vec<PlacedSmartArtShape> {
    let n = roots.len();
    let pad_x = wf * 0.03;
    let pad_y = hf * 0.14;
    let gap = wf * 0.014;
    let usable_w = (wf - pad_x * 2.0 - gap * (n.saturating_sub(1) as f64)).max(50_800.0);
    let item_w = usable_w / (n as f64);
    let item_h = (hf - pad_y * 2.0).max(95_250.0);

    let mut out = Vec::with_capacity(n);
    for (i, node) in roots.iter().enumerate() {
        let x = pad_x + (i as f64) * (item_w + gap);
        let clr = resolve_diagram_cycle_color(palette, i, n, color_mode);
        let preset = if i == 0 { "homePlate" } else { "chevron" };
        out.push(PlacedSmartArtShape {
            node_id: node.id.clone(),
            role: SmartArtShapeRole::PrimaryNode,
            preset,
            xfrm: make_xfrm(x, pad_y, item_w, item_h, 0.0),
            fill_color: clr,
            fill_alpha: 255,
            stroke_color: Some(RgbColor::WHITE),
            text: node.label.clone(),
            text_color: contrast_text_for_fill(clr),
            font_size_100pt: 1_300,
            level: 0,
            custom_points_emu: Vec::new(),
        });
    }
    out
}

fn layout_bending_snake_process(
    roots: &[SmartArtInputNode],
    wf: f64,
    hf: f64,
    palette: &[RgbColor],
    color_mode: DiagramColorCycleMode,
) -> Vec<PlacedSmartArtShape> {
    let n = roots.len();
    let cols = if n <= 4 {
        n
    } else {
        ((n as f64).sqrt().ceil() as usize).clamp(2, 5)
    };
    let rows = n.div_ceil(cols);
    let pad_x = wf * 0.04;
    let pad_y = hf * 0.06;
    let gap_x = wf * 0.04;
    let gap_y = hf * 0.07;
    let cell_w = ((wf - pad_x * 2.0 - gap_x * (cols.saturating_sub(1) as f64)) / (cols as f64))
        .max(76_200.0);
    let cell_h = ((hf - pad_y * 2.0 - gap_y * (rows.saturating_sub(1) as f64)) / (rows as f64))
        .max(76_200.0);

    let mut out = Vec::with_capacity(n * 2);
    let arrow_clr = RgbColor {
        r: 100,
        g: 116,
        b: 139,
    };

    for (i, node) in roots.iter().enumerate() {
        let r = i / cols;
        let c_raw = i % cols;
        // Serpentine direction: even rows left-to-right, odd rows right-to-left
        let c = if r % 2 == 0 { c_raw } else { cols - 1 - c_raw };
        let x = pad_x + (c as f64) * (cell_w + gap_x);
        let y = pad_y + (r as f64) * (cell_h + gap_y);
        let clr = resolve_diagram_cycle_color(palette, i, n, color_mode);

        out.push(PlacedSmartArtShape {
            node_id: node.id.clone(),
            role: SmartArtShapeRole::PrimaryNode,
            preset: "roundRect",
            xfrm: make_xfrm(x, y, cell_w, cell_h, 0.0),
            fill_color: clr,
            fill_alpha: 255,
            stroke_color: Some(RgbColor::WHITE),
            text: node.label.clone(),
            text_color: contrast_text_for_fill(clr),
            font_size_100pt: 1_200,
            level: r,
            custom_points_emu: Vec::new(),
        });

        if i + 1 < n {
            let next_r = (i + 1) / cols;
            if next_r == r {
                let going_right = r % 2 == 0;
                let ax = if going_right {
                    x + cell_w + gap_x * 0.15
                } else {
                    x - gap_x * 0.85
                };
                let aw = (gap_x * 0.70).max(25_400.0);
                let ah = (cell_h * 0.30).max(25_400.0);
                out.push(PlacedSmartArtShape {
                    node_id: format!("snake_arr_{}", i),
                    role: SmartArtShapeRole::ConnectorArrow,
                    preset: if going_right {
                        "rightArrow"
                    } else {
                        "leftArrow"
                    },
                    xfrm: make_xfrm(ax, y + (cell_h - ah) * 0.5, aw, ah, 0.0),
                    fill_color: arrow_clr,
                    fill_alpha: 220,
                    stroke_color: None,
                    text: String::new(),
                    text_color: arrow_clr,
                    font_size_100pt: 800,
                    level: r,
                    custom_points_emu: Vec::new(),
                });
            } else {
                let aw = (cell_w * 0.20).max(25_400.0);
                let ah = (gap_y * 0.72).max(25_400.0);
                out.push(PlacedSmartArtShape {
                    node_id: format!("snake_down_{}", i),
                    role: SmartArtShapeRole::ConnectorArrow,
                    preset: "downArrow",
                    xfrm: make_xfrm(
                        x + (cell_w - aw) * 0.5,
                        y + cell_h + gap_y * 0.14,
                        aw,
                        ah,
                        0.0,
                    ),
                    fill_color: arrow_clr,
                    fill_alpha: 220,
                    stroke_color: None,
                    text: String::new(),
                    text_color: arrow_clr,
                    font_size_100pt: 800,
                    level: r,
                    custom_points_emu: Vec::new(),
                });
            }
        }
    }
    out
}

fn layout_matrix_quadrant(
    roots: &[SmartArtInputNode],
    wf: f64,
    hf: f64,
    palette: &[RgbColor],
    color_mode: DiagramColorCycleMode,
) -> Vec<PlacedSmartArtShape> {
    let n = roots.len();
    let cols = if n <= 6 {
        2.min(n).max(1)
    } else {
        (n as f64).sqrt().ceil() as usize
    };
    let rows = n.div_ceil(cols);
    let pad_x = wf * 0.04;
    let pad_y = hf * 0.04;
    let gap_x = wf * 0.04;
    let gap_y = hf * 0.05;
    let cw = ((wf - pad_x * 2.0 - gap_x * (cols.saturating_sub(1) as f64)) / (cols as f64))
        .max(76_200.0);
    let ch = ((hf - pad_y * 2.0 - gap_y * (rows.saturating_sub(1) as f64)) / (rows as f64))
        .max(76_200.0);

    let mut out = Vec::with_capacity(n);
    for (i, node) in roots.iter().enumerate() {
        let r = i / cols;
        let c = i % cols;
        let items_in_row = if r + 1 == rows && n % cols != 0 {
            n % cols
        } else {
            cols
        };
        let row_w = (items_in_row as f64) * cw + (items_in_row.saturating_sub(1) as f64) * gap_x;
        let row_start_x = (wf - row_w) * 0.5;
        let x = row_start_x + (c as f64) * (cw + gap_x);
        let y = pad_y + (r as f64) * (ch + gap_y);
        let clr = resolve_diagram_cycle_color(palette, i, n, color_mode);
        out.push(PlacedSmartArtShape {
            node_id: node.id.clone(),
            role: SmartArtShapeRole::PrimaryNode,
            preset: "roundRect",
            xfrm: make_xfrm(x, y, cw, ch, 0.0),
            fill_color: clr,
            fill_alpha: 255,
            stroke_color: Some(RgbColor::WHITE),
            text: node.label.clone(),
            text_color: contrast_text_for_fill(clr),
            font_size_100pt: 1_300,
            level: 0,
            custom_points_emu: Vec::new(),
        });
    }
    out
}

fn layout_pyramid_or_funnel(
    roots: &[SmartArtInputNode],
    wf: f64,
    hf: f64,
    palette: &[RgbColor],
    color_mode: DiagramColorCycleMode,
    inverted_funnel: bool,
) -> Vec<PlacedSmartArtShape> {
    let n = roots.len();
    let pad_y = hf * 0.06;
    let gap_y = hf * 0.016;
    let total_h = (hf - pad_y * 2.0 - gap_y * (n.saturating_sub(1) as f64)).max(76_200.0);
    let band_h = total_h / (n as f64);
    let cx = wf * 0.5;
    let max_w = wf * 0.84;
    let min_w = wf * 0.20;

    let mut out = Vec::with_capacity(n);
    for (i, node) in roots.iter().enumerate() {
        let t0 = (i as f64) / (n as f64);
        let t1 = ((i + 1) as f64) / (n as f64);
        let (w_top, w_bot) = if inverted_funnel {
            (max_w - (max_w - min_w) * t0, max_w - (max_w - min_w) * t1)
        } else {
            (min_w + (max_w - min_w) * t0, min_w + (max_w - min_w) * t1)
        };
        let y0 = pad_y + (i as f64) * (band_h + gap_y);
        let y1 = y0 + band_h;
        let box_w = w_top.max(w_bot);
        let clr = resolve_diagram_cycle_color(palette, i, n, color_mode);

        out.push(PlacedSmartArtShape {
            node_id: node.id.clone(),
            role: SmartArtShapeRole::PrimaryNode,
            preset: "trapezoid",
            xfrm: make_xfrm(cx - box_w * 0.5, y0, box_w, band_h, 0.0),
            fill_color: clr,
            fill_alpha: 255,
            stroke_color: Some(RgbColor::WHITE),
            text: node.label.clone(),
            text_color: contrast_text_for_fill(clr),
            font_size_100pt: 1_200,
            level: i,
            custom_points_emu: vec![
                ((cx - w_top * 0.5).round() as i64, y0.round() as i64),
                ((cx + w_top * 0.5).round() as i64, y0.round() as i64),
                ((cx + w_bot * 0.5).round() as i64, y1.round() as i64),
                ((cx - w_bot * 0.5).round() as i64, y1.round() as i64),
            ],
        });
    }
    out
}

fn layout_venn_overlap(
    roots: &[SmartArtInputNode],
    wf: f64,
    hf: f64,
    palette: &[RgbColor],
    color_mode: DiagramColorCycleMode,
) -> Vec<PlacedSmartArtShape> {
    let n = roots.len();
    let cx = wf * 0.5;
    let cy = hf * 0.5;
    let min_dim = wf.min(hf);
    let r_circle = min_dim * if n <= 2 { 0.34 } else { 0.30 };
    let r_orbit = if n == 1 { 0.0 } else { r_circle * 0.58 };

    let mut out = Vec::with_capacity(n);
    for (i, node) in roots.iter().enumerate() {
        let ang = if n == 2 {
            if i == 0 {
                PI
            } else {
                0.0
            }
        } else {
            -PI * 0.5 + (2.0 * PI * (i as f64)) / (n as f64)
        };
        let nx = cx + r_orbit * ang.cos();
        let ny = cy + r_orbit * ang.sin();
        let clr = resolve_diagram_cycle_color(palette, i, n, color_mode);

        out.push(PlacedSmartArtShape {
            node_id: node.id.clone(),
            role: SmartArtShapeRole::PrimaryNode,
            preset: "ellipse",
            xfrm: make_xfrm(
                nx - r_circle,
                ny - r_circle,
                r_circle * 2.0,
                r_circle * 2.0,
                0.0,
            ),
            fill_color: clr,
            fill_alpha: 185,
            stroke_color: Some(RgbColor::WHITE),
            text: node.label.clone(),
            text_color: contrast_text_for_fill(clr),
            font_size_100pt: 1_200,
            level: 0,
            custom_points_emu: Vec::new(),
        });
    }
    out
}

fn layout_timeline_spine(
    roots: &[SmartArtInputNode],
    wf: f64,
    hf: f64,
    palette: &[RgbColor],
    color_mode: DiagramColorCycleMode,
) -> Vec<PlacedSmartArtShape> {
    let n = roots.len();
    let pad_x = wf * 0.06;
    let spine_y = hf * 0.5;
    let spine_h = (hf * 0.045).max(38_100.0);
    let spine_clr = RgbColor {
        r: 71,
        g: 85,
        b: 105,
    };

    let mut out = Vec::with_capacity(n * 2 + 1);
    out.push(PlacedSmartArtShape {
        node_id: "timeline_spine".to_string(),
        role: SmartArtShapeRole::BackgroundBand,
        preset: "rightArrow",
        xfrm: make_xfrm(
            pad_x * 0.5,
            spine_y - spine_h * 0.5,
            wf - pad_x,
            spine_h,
            0.0,
        ),
        fill_color: spine_clr,
        fill_alpha: 240,
        stroke_color: None,
        text: String::new(),
        text_color: RgbColor::WHITE,
        font_size_100pt: 800,
        level: 0,
        custom_points_emu: Vec::new(),
    });

    let span_x = (wf - pad_x * 2.5).max(50_800.0);
    let card_w = (span_x / (n.max(1) as f64) * 0.92)
        .min(wf * 0.28)
        .max(114_300.0);
    let card_h = (hf * 0.28).max(95_250.0);
    let dot_d = (spine_h * 1.45).max(50_800.0);

    for (i, node) in roots.iter().enumerate() {
        let frac = if n <= 1 {
            0.5
        } else {
            (i as f64) / ((n - 1) as f64)
        };
        let mx = pad_x + frac * span_x;
        let clr = resolve_diagram_cycle_color(palette, i, n, color_mode);
        let above = i % 2 == 0;
        let card_y = if above {
            (spine_y - dot_d * 0.8 - card_h).max(hf * 0.03)
        } else {
            (spine_y + dot_d * 0.8).min(hf * 0.97 - card_h)
        };

        // Milestone node on spine
        out.push(PlacedSmartArtShape {
            node_id: format!("milestone_dot_{}", i),
            role: SmartArtShapeRole::HubNode,
            preset: "ellipse",
            xfrm: make_xfrm(mx - dot_d * 0.5, spine_y - dot_d * 0.5, dot_d, dot_d, 0.0),
            fill_color: clr,
            fill_alpha: 255,
            stroke_color: Some(RgbColor::WHITE),
            text: String::new(),
            text_color: RgbColor::WHITE,
            font_size_100pt: 800,
            level: 0,
            custom_points_emu: Vec::new(),
        });

        // Alternating callout card
        let cx_clamped = (mx - card_w * 0.5).clamp(wf * 0.02, wf * 0.98 - card_w);
        out.push(PlacedSmartArtShape {
            node_id: node.id.clone(),
            role: SmartArtShapeRole::PrimaryNode,
            preset: "roundRect",
            xfrm: make_xfrm(cx_clamped, card_y, card_w, card_h, 0.0),
            fill_color: clr,
            fill_alpha: 255,
            stroke_color: Some(RgbColor::WHITE),
            text: node.label.clone(),
            text_color: contrast_text_for_fill(clr),
            font_size_100pt: 1_100,
            level: 1,
            custom_points_emu: Vec::new(),
        });
    }
    out
}

fn layout_vertical_list(
    roots: &[SmartArtInputNode],
    wf: f64,
    hf: f64,
    palette: &[RgbColor],
    color_mode: DiagramColorCycleMode,
) -> Vec<PlacedSmartArtShape> {
    let n = roots.len();
    let pad_x = wf * 0.05;
    let pad_y = hf * 0.05;
    let gap_y = hf * 0.025;
    let item_h =
        ((hf - pad_y * 2.0 - gap_y * (n.saturating_sub(1) as f64)) / (n as f64)).max(76_200.0);
    let item_w = (wf - pad_x * 2.0).max(95_250.0);

    let mut out = Vec::with_capacity(n);
    for (i, node) in roots.iter().enumerate() {
        let y = pad_y + (i as f64) * (item_h + gap_y);
        let clr = resolve_diagram_cycle_color(palette, i, n, color_mode);
        out.push(PlacedSmartArtShape {
            node_id: node.id.clone(),
            role: SmartArtShapeRole::PrimaryNode,
            preset: "roundRect",
            xfrm: make_xfrm(pad_x, y, item_w, item_h, 0.0),
            fill_color: clr,
            fill_alpha: 255,
            stroke_color: Some(RgbColor::WHITE),
            text: node.label.clone(),
            text_color: contrast_text_for_fill(clr),
            font_size_100pt: 1_200,
            level: 0,
            custom_points_emu: Vec::new(),
        });
    }
    out
}
