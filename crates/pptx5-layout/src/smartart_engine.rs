use pptx5_geom::PresetId;
use pptx5_model::{
    parse_paragraphs, resolve_color_with_ph, Angle60k, ArrowEndKind, AutofitMode, DashPreset, Emu,
    ExtraShapeEffects, FillStyle, GeometrySource, NineLevelStyleSheet, ParagraphModel, PropMask,
    RawGroupNode, RawSceneNode, RawShapeStyle, RgbColor, RunPropMask, RunStylePatch, ShapeFlags,
    StrokeStyle, TextAlign, TextAnchor, TextBodyProps, TextLevelStyle, TextRunModel, Transform2D,
};
use pptx5_xml::XmlElement;
use std::collections::{BTreeMap, HashMap};
use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagramPointKind {
    Doc,
    Node,
    Assistant,
    ParentTransition,
    SiblingTransition,
    Presentation,
}

impl DiagramPointKind {
    pub fn from_xml(s: Option<&str>) -> Self {
        match s.map(|v| v.trim()) {
            Some("doc") => Self::Doc,
            Some("asst") => Self::Assistant,
            Some("parTrans") => Self::ParentTransition,
            Some("sibTrans") => Self::SiblingTransition,
            Some("pres") => Self::Presentation,
            _ => Self::Node,
        }
    }
}

#[derive(Debug, Clone)]
pub struct DiagramPoint {
    pub model_id: String,
    pub kind: DiagramPointKind,
    pub paragraphs: Vec<ParagraphModel>,
    pub children: Vec<usize>,
    pub assistants: Vec<usize>,
    pub parent: Option<usize>,
    pub depth: usize,
}

impl DiagramPoint {
    pub fn has_visible_text(&self) -> bool {
        self.paragraphs
            .iter()
            .any(|p| p.runs.iter().any(|r| !r.text.trim().is_empty()))
    }
}

#[derive(Debug, Clone)]
pub struct DiagramDataGraph {
    pub points: Vec<DiagramPoint>,
    pub root_indices: Vec<usize>,
    pub max_depth: usize,
}

impl DiagramDataGraph {
    pub fn from_data_model_xml(
        data_root: &XmlElement,
        theme: &pptx5_model::ThemePalette,
        color_map: &BTreeMap<String, String>,
    ) -> Option<Self> {
        let pt_lst = data_root.find_child("ptLst")?;
        let mut points: Vec<DiagramPoint> = Vec::new();
        let mut id_to_idx: HashMap<String, usize> = HashMap::new();
        let mut doc_idx: Option<usize> = None;

        for pt in pt_lst.child_elements() {
            if pt.local_name() != "pt" {
                continue;
            }
            let model_id = pt.attr("modelId").unwrap_or("").to_string();
            let kind = DiagramPointKind::from_xml(pt.attr("type"));
            let paragraphs = pt
                .find_child("t")
                .map(|t| parse_paragraphs(t, theme, color_map))
                .unwrap_or_default();
            let idx = points.len();
            if kind == DiagramPointKind::Doc && doc_idx.is_none() {
                doc_idx = Some(idx);
            }
            if !model_id.is_empty() {
                id_to_idx.insert(model_id.clone(), idx);
            }
            points.push(DiagramPoint {
                model_id,
                kind,
                paragraphs,
                children: Vec::new(),
                assistants: Vec::new(),
                parent: None,
                depth: 0,
            });
        }

        if points.is_empty() {
            return None;
        }

        if let Some(cxn_lst) = data_root.find_child("cxnLst") {
            let mut edges: Vec<(usize, usize, u32)> = Vec::new();
            for cxn in cxn_lst.child_elements() {
                if cxn.local_name() != "cxn" {
                    continue;
                }
                let ctype = cxn.attr("type").unwrap_or("parOf");
                if ctype != "parOf" {
                    continue;
                }
                let src = cxn.attr("srcId").unwrap_or("");
                let dst = cxn.attr("destId").unwrap_or("");
                let ord = cxn.attr_u32("srcOrd").unwrap_or(0);
                if let (Some(&si), Some(&di)) = (id_to_idx.get(src), id_to_idx.get(dst)) {
                    if si != di {
                        edges.push((si, di, ord));
                    }
                }
            }
            edges.sort_by_key(|&(si, _, ord)| (si, ord));
            for (si, di, _) in edges {
                let dst_kind = points[di].kind;
                if matches!(
                    dst_kind,
                    DiagramPointKind::Node | DiagramPointKind::Assistant
                ) {
                    points[di].parent = Some(si);
                    if dst_kind == DiagramPointKind::Assistant {
                        points[si].assistants.push(di);
                    } else {
                        points[si].children.push(di);
                    }
                }
            }
        }

        let mut root_indices: Vec<usize> = Vec::new();
        if let Some(di) = doc_idx {
            let doc_children = points[di].children.clone();
            if !doc_children.is_empty() {
                root_indices = doc_children;
            }
        }
        if root_indices.is_empty() {
            for (idx, pt) in points.iter().enumerate() {
                if pt.kind == DiagramPointKind::Node
                    && (pt.parent.is_none() || pt.parent == doc_idx)
                    && pt.has_visible_text()
                {
                    root_indices.push(idx);
                }
            }
        }
        if root_indices.is_empty() {
            for (idx, pt) in points.iter().enumerate() {
                if pt.kind == DiagramPointKind::Node && pt.has_visible_text() {
                    root_indices.push(idx);
                }
            }
        }
        if root_indices.is_empty() {
            return None;
        }

        let mut max_depth = 1usize;
        let mut stack: Vec<(usize, usize)> = root_indices.iter().map(|&r| (r, 1)).collect();
        let mut visited = vec![false; points.len()];
        while let Some((u, d)) = stack.pop() {
            if visited[u] {
                continue;
            }
            visited[u] = true;
            points[u].depth = d;
            max_depth = max_depth.max(d);
            for &ch in &points[u].children.clone() {
                stack.push((ch, d + 1));
            }
            for &asst in &points[u].assistants.clone() {
                stack.push((asst, d + 1));
            }
        }

        Some(Self {
            points,
            root_indices,
            max_depth,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmartArtAlgorithmFamily {
    LinearProcess,
    SnakeFlow,
    RadialCycle,
    HierarchyTree,
    PyramidStack,
    MatrixGrid,
    VennRings,
    ChevronSteps,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstraintAttr {
    Width,
    Height,
    Left,
    Top,
    Right,
    Bottom,
    CenterX,
    CenterY,
    PrimaryFontSize,
    SiblingSpacing,
    SecondarySiblingSpacing,
}

impl ConstraintAttr {
    pub fn from_xml(s: &str) -> Option<Self> {
        match s.trim() {
            "w" => Some(Self::Width),
            "h" => Some(Self::Height),
            "l" => Some(Self::Left),
            "t" => Some(Self::Top),
            "r" => Some(Self::Right),
            "b" => Some(Self::Bottom),
            "ctrX" => Some(Self::CenterX),
            "ctrY" => Some(Self::CenterY),
            "primFontSz" => Some(Self::PrimaryFontSize),
            "sibSp" => Some(Self::SiblingSpacing),
            "secSibSp" => Some(Self::SecondarySiblingSpacing),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct DiagramConstraintRule {
    pub attr: ConstraintAttr,
    pub ref_attr: Option<ConstraintAttr>,
    pub factor: f64,
    pub explicit_val: Option<f64>,
}

#[derive(Debug, Clone, Copy)]
pub struct SolvedConstraintValues {
    pub box_w_ratio: f64,
    pub box_h_ratio: f64,
    pub sib_sp_ratio: f64,
    pub sec_sp_ratio: f64,
    pub prim_font_pt: f64,
}

impl Default for SolvedConstraintValues {
    fn default() -> Self {
        Self {
            box_w_ratio: 0.82,
            box_h_ratio: 0.72,
            sib_sp_ratio: 0.12,
            sec_sp_ratio: 0.14,
            prim_font_pt: 16.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SmartArtLayoutSpec {
    pub unique_id: String,
    pub category: String,
    pub family: SmartArtAlgorithmFamily,
    pub node_preset: PresetId,
    pub show_connectors: bool,
    pub snake_cols: usize,
    pub constraints: Vec<DiagramConstraintRule>,
}

impl Default for SmartArtLayoutSpec {
    fn default() -> Self {
        Self {
            unique_id: String::new(),
            category: String::new(),
            family: SmartArtAlgorithmFamily::LinearProcess,
            node_preset: PresetId::from_name("roundRect").unwrap_or(PresetId::RECT),
            show_connectors: true,
            snake_cols: 3,
            constraints: Vec::new(),
        }
    }
}

fn map_diagram_shape_preset(stype: &str) -> Option<PresetId> {
    match stype.trim() {
        "rect" => Some(PresetId::RECT),
        "roundRect" => Some(PresetId::from_name("roundRect").unwrap_or(PresetId::RECT)),
        "ellipse" => Some(PresetId::from_name("ellipse").unwrap_or(PresetId::RECT)),
        "chevron" => Some(
            PresetId::from_name("chevron")
                .unwrap_or(PresetId::from_name("homePlate").unwrap_or(PresetId::RECT)),
        ),
        "homePlate" => Some(PresetId::from_name("homePlate").unwrap_or(PresetId::RECT)),
        "trapezoid" => Some(PresetId::from_name("trapezoid").unwrap_or(PresetId::RECT)),
        "triangle" => Some(PresetId::from_name("triangle").unwrap_or(PresetId::RECT)),
        "diamond" => Some(PresetId::from_name("diamond").unwrap_or(PresetId::RECT)),
        "hexagon" => Some(
            PresetId::from_name("hexagon")
                .unwrap_or(PresetId::from_name("roundRect").unwrap_or(PresetId::RECT)),
        ),
        "Snip1Rect" | "snip1Rect" => {
            Some(PresetId::from_name("snip1Rect").unwrap_or(PresetId::RECT))
        }
        _ => None,
    }
}

fn scan_layout_xml_recursive(
    el: &XmlElement,
    alg_counts: &mut BTreeMap<String, usize>,
    detected_shape: &mut Option<PresetId>,
    has_conn: &mut bool,
    constraints: &mut Vec<DiagramConstraintRule>,
    node_count_ctx: usize,
    max_depth_ctx: usize,
) {
    match el.local_name() {
        "alg" => {
            if let Some(t) = el.attr("type") {
                if t == "conn" {
                    *has_conn = true;
                }
                *alg_counts.entry(t.to_string()).or_insert(0) += 1;
            }
        }
        "shape" => {
            if detected_shape.is_none() {
                if let Some(st) = el.attr("type") {
                    if !matches!(st, "conn" | "rightArrow" | "none" | "") {
                        if let Some(pid) = map_diagram_shape_preset(st) {
                            *detected_shape = Some(pid);
                        }
                    } else if st == "rightArrow" {
                        *has_conn = true;
                    }
                }
            }
        }
        "constr" => {
            if let Some(t_str) = el.attr("type") {
                if let Some(attr) = ConstraintAttr::from_xml(t_str) {
                    let ref_attr = el.attr("refType").and_then(ConstraintAttr::from_xml);
                    let factor = el
                        .attr("fact")
                        .and_then(|s| s.parse::<f64>().ok())
                        .unwrap_or(1.0);
                    let explicit_val = el.attr("val").and_then(|s| s.parse::<f64>().ok());
                    constraints.push(DiagramConstraintRule {
                        attr,
                        ref_attr,
                        factor,
                        explicit_val,
                    });
                }
            }
        }
        "choose" => {
            for branch in el.child_elements() {
                if branch.local_name() == "if" {
                    if eval_choose_predicate(branch, node_count_ctx, max_depth_ctx) {
                        for sub in branch.child_elements() {
                            scan_layout_xml_recursive(
                                sub,
                                alg_counts,
                                detected_shape,
                                has_conn,
                                constraints,
                                node_count_ctx,
                                max_depth_ctx,
                            );
                        }
                        break;
                    }
                } else if branch.local_name() == "else" {
                    for sub in branch.child_elements() {
                        scan_layout_xml_recursive(
                            sub,
                            alg_counts,
                            detected_shape,
                            has_conn,
                            constraints,
                            node_count_ctx,
                            max_depth_ctx,
                        );
                    }
                }
            }
            return;
        }
        _ => {}
    }

    for child in el.child_elements() {
        scan_layout_xml_recursive(
            child,
            alg_counts,
            detected_shape,
            has_conn,
            constraints,
            node_count_ctx,
            max_depth_ctx,
        );
    }
}

fn eval_choose_predicate(if_el: &XmlElement, node_count: usize, max_depth: usize) -> bool {
    let func = if_el.attr("func").unwrap_or("cnt");
    let op = if_el.attr("op").unwrap_or("equ");
    let val_num = if_el
        .attr("val")
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(0);
    let lhs: i64 = match func {
        "cnt" => node_count as i64,
        "maxDepth" => max_depth as i64,
        "pos" => 1,
        "revPos" => node_count as i64,
        _ => return true,
    };
    match op {
        "equ" => lhs == val_num,
        "neq" => lhs != val_num,
        "gt" => lhs > val_num,
        "gte" => lhs >= val_num,
        "lt" => lhs < val_num,
        "lte" => lhs <= val_num,
        _ => true,
    }
}

impl SmartArtLayoutSpec {
    pub fn from_layout_def_and_graph(
        layout_root: Option<&XmlElement>,
        graph: &DiagramDataGraph,
    ) -> Self {
        let mut spec = Self::default();
        let flat_count = graph
            .points
            .iter()
            .filter(|p| matches!(p.kind, DiagramPointKind::Node | DiagramPointKind::Assistant))
            .count()
            .max(1);

        if let Some(root) = layout_root {
            spec.unique_id = root.attr("uniqueId").unwrap_or("").to_string();
            if let Some(cat_lst) = root.find_child("catLst") {
                if let Some(cat) = cat_lst.find_child("cat") {
                    spec.category = cat.attr("type").unwrap_or("").to_string();
                }
            }

            let mut alg_counts = BTreeMap::new();
            let mut detected_shape = None;
            let mut has_conn = false;
            let mut constraints = Vec::new();
            scan_layout_xml_recursive(
                root,
                &mut alg_counts,
                &mut detected_shape,
                &mut has_conn,
                &mut constraints,
                flat_count,
                graph.max_depth,
            );
            spec.constraints = constraints;
            if let Some(pid) = detected_shape {
                spec.node_preset = pid;
            }
            spec.show_connectors = has_conn;

            let uid_low = spec.unique_id.to_ascii_lowercase();
            let cat_low = spec.category.to_ascii_lowercase();

            if alg_counts.contains_key("hierChild")
                || alg_counts.contains_key("hierRoot")
                || cat_low.contains("hierarchy")
                || uid_low.contains("orgchart")
                || uid_low.contains("hier")
            {
                spec.family = SmartArtAlgorithmFamily::HierarchyTree;
                spec.show_connectors = true;
            } else if alg_counts.contains_key("pyra")
                || cat_low.contains("pyramid")
                || uid_low.contains("pyramid")
            {
                spec.family = SmartArtAlgorithmFamily::PyramidStack;
                spec.node_preset = PresetId::from_name("trapezoid").unwrap_or(PresetId::RECT);
            } else if alg_counts.contains_key("cycle")
                || cat_low.contains("cycle")
                || uid_low.contains("cycle")
                || uid_low.contains("radial")
            {
                if uid_low.contains("venn") {
                    spec.family = SmartArtAlgorithmFamily::VennRings;
                    spec.node_preset = PresetId::from_name("ellipse").unwrap_or(PresetId::RECT);
                } else {
                    spec.family = SmartArtAlgorithmFamily::RadialCycle;
                }
            } else if uid_low.contains("venn") {
                spec.family = SmartArtAlgorithmFamily::VennRings;
                spec.node_preset = PresetId::from_name("ellipse").unwrap_or(PresetId::RECT);
            } else if uid_low.contains("matrix") || cat_low.contains("matrix") {
                spec.family = SmartArtAlgorithmFamily::MatrixGrid;
            } else if alg_counts.contains_key("snake")
                || uid_low.contains("snake")
                || uid_low.contains("bending")
            {
                spec.family = SmartArtAlgorithmFamily::SnakeFlow;
                spec.snake_cols = if flat_count <= 4 { 2 } else { 3 };
            } else if uid_low.contains("chevron") {
                spec.family = SmartArtAlgorithmFamily::ChevronSteps;
                spec.node_preset = PresetId::from_name("chevron")
                    .unwrap_or(PresetId::from_name("homePlate").unwrap_or(PresetId::RECT));
            } else {
                spec.family = SmartArtAlgorithmFamily::LinearProcess;
            }
        } else if graph.max_depth >= 2 && graph.root_indices.len() <= 2 {
            let has_branching = graph.points.iter().any(|p| !p.children.is_empty());
            if has_branching {
                spec.family = SmartArtAlgorithmFamily::HierarchyTree;
            }
        }

        spec
    }

    pub fn solve_constraints(&self) -> SolvedConstraintValues {
        let mut out = SolvedConstraintValues::default();
        for rule in &self.constraints {
            match rule.attr {
                ConstraintAttr::PrimaryFontSize => {
                    if let Some(v) = rule.explicit_val {
                        if (6.0..=72.0).contains(&v) {
                            out.prim_font_pt = v;
                        }
                    }
                }
                ConstraintAttr::SiblingSpacing => {
                    if (0.01..=0.55).contains(&rule.factor) {
                        out.sib_sp_ratio = rule.factor;
                    }
                }
                ConstraintAttr::SecondarySiblingSpacing => {
                    if (0.01..=0.55).contains(&rule.factor) {
                        out.sec_sp_ratio = rule.factor;
                    }
                }
                ConstraintAttr::Width if rule.ref_attr == Some(ConstraintAttr::Width) => {
                    if (0.20..=0.98).contains(&rule.factor) {
                        out.box_w_ratio = rule.factor;
                    }
                }
                ConstraintAttr::Height
                    if rule.ref_attr == Some(ConstraintAttr::Height)
                        && (0.20..=0.98).contains(&rule.factor) =>
                {
                    out.box_h_ratio = rule.factor;
                }
                _ => {}
            }
        }
        out
    }
}

pub fn parse_diagram_colors_palette(
    colors_root: Option<&XmlElement>,
    theme: &pptx5_model::ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> Vec<(RgbColor, u8)> {
    let mut palette = Vec::new();
    if let Some(root) = colors_root {
        for sd in root.child_elements() {
            if sd.local_name() == "styleLbl" {
                if let Some(fl) = sd.find_child("fillClrLst") {
                    for clr_child in fl.child_elements() {
                        let mut wrap = XmlElement::new("w");
                        wrap.children
                            .push(pptx5_xml::XmlNode::Element(clr_child.clone()));
                        if let Some(ca) = resolve_color_with_ph(&wrap, theme, color_map, None) {
                            palette.push(ca);
                        }
                    }
                    if !palette.is_empty() {
                        break;
                    }
                }
            }
        }
    }
    if palette.is_empty() {
        for slot in [
            "accent1", "accent2", "accent3", "accent4", "accent5", "accent6",
        ] {
            let c = theme.resolve_slot(slot, color_map).unwrap_or(RgbColor {
                r: 68,
                g: 114,
                b: 196,
            });
            palette.push((c, 255));
        }
    }
    palette
}

#[allow(clippy::too_many_arguments)]
pub fn compile_smartart_diagram(
    data_root: &XmlElement,
    layout_root: Option<&XmlElement>,
    colors_root: Option<&XmlElement>,
    gf_id: u32,
    gf_name: &str,
    gf_flags: ShapeFlags,
    gf_xfrm: Transform2D,
    theme: &pptx5_model::ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> Option<RawGroupNode> {
    let graph = DiagramDataGraph::from_data_model_xml(data_root, theme, color_map)?;
    let spec = SmartArtLayoutSpec::from_layout_def_and_graph(layout_root, &graph);
    let solved = spec.solve_constraints();
    let palette = parse_diagram_colors_palette(colors_root, theme, color_map);
    let text_fg = theme
        .resolve_slot("lt1", color_map)
        .unwrap_or(RgbColor::WHITE);

    let total_w = gf_xfrm.cx.0.max(914_400);
    let total_h = gf_xfrm.cy.0.max(457_200);

    let mut flat_nodes: Vec<usize> = Vec::new();
    collect_visible_preorder(&graph, &graph.root_indices, &mut flat_nodes);
    if flat_nodes.is_empty() {
        return None;
    }

    let mut children: Vec<RawSceneNode> = Vec::new();
    let mut next_id = gf_id.wrapping_mul(1000).wrapping_add(1);

    match spec.family {
        SmartArtAlgorithmFamily::LinearProcess => {
            layout_linear_process(
                &graph,
                &flat_nodes,
                &spec,
                &solved,
                &palette,
                text_fg,
                total_w,
                total_h,
                &mut next_id,
                &mut children,
            );
        }
        SmartArtAlgorithmFamily::ChevronSteps => {
            layout_chevron_steps(
                &graph,
                &flat_nodes,
                &solved,
                &palette,
                text_fg,
                total_w,
                total_h,
                &mut next_id,
                &mut children,
            );
        }
        SmartArtAlgorithmFamily::SnakeFlow => {
            layout_snake_flow(
                &graph,
                &flat_nodes,
                &spec,
                &solved,
                &palette,
                text_fg,
                total_w,
                total_h,
                &mut next_id,
                &mut children,
            );
        }
        SmartArtAlgorithmFamily::RadialCycle => {
            layout_radial_cycle(
                &graph,
                &flat_nodes,
                &spec,
                &solved,
                &palette,
                text_fg,
                total_w,
                total_h,
                &mut next_id,
                &mut children,
            );
        }
        SmartArtAlgorithmFamily::HierarchyTree => {
            layout_hierarchy_org_chart(
                &graph,
                &spec,
                &solved,
                &palette,
                text_fg,
                total_w,
                total_h,
                &mut next_id,
                &mut children,
            );
        }
        SmartArtAlgorithmFamily::PyramidStack => {
            layout_pyramid_stack(
                &graph,
                &flat_nodes,
                &solved,
                &palette,
                text_fg,
                total_w,
                total_h,
                &mut next_id,
                &mut children,
            );
        }
        SmartArtAlgorithmFamily::MatrixGrid => {
            layout_matrix_grid(
                &graph,
                &flat_nodes,
                &spec,
                &solved,
                &palette,
                text_fg,
                total_w,
                total_h,
                &mut next_id,
                &mut children,
            );
        }
        SmartArtAlgorithmFamily::VennRings => {
            layout_venn_rings(
                &graph,
                &flat_nodes,
                &solved,
                &palette,
                text_fg,
                total_w,
                total_h,
                &mut next_id,
                &mut children,
            );
        }
    }

    Some(RawGroupNode {
        id: gf_id,
        name: gf_name.to_string(),
        flags: gf_flags,
        xfrm: gf_xfrm,
        ch_off: (Emu(0), Emu(0)),
        ch_ext: (Emu(total_w), Emu(total_h)),
        group_fill: None,
        children,
    })
}

fn collect_visible_preorder(graph: &DiagramDataGraph, roots: &[usize], out: &mut Vec<usize>) {
    for &r in roots {
        let pt = &graph.points[r];
        if pt.has_visible_text() || !pt.children.is_empty() {
            out.push(r);
        }
        for &asst in &pt.assistants {
            if graph.points[asst].has_visible_text() {
                out.push(asst);
            }
        }
        collect_visible_preorder(graph, &pt.children, out);
    }
}

#[allow(clippy::too_many_arguments)]
fn build_smartart_box_shape(
    shape_id: u32,
    name: String,
    x: i64,
    y: i64,
    w: i64,
    h: i64,
    preset: PresetId,
    adjustments: Vec<(String, i64)>,
    fill_color: RgbColor,
    fill_alpha: u8,
    stroke_color: Option<RgbColor>,
    paragraphs: &[ParagraphModel],
    text_fg: RgbColor,
    font_pt: f64,
) -> RawSceneNode {
    let mut mask = PropMask::default();
    mask.set(PropMask::XFRM | PropMask::GEOM | PropMask::FILL | PropMask::STROKE);
    let mut flags = ShapeFlags::default();
    if stroke_color.is_none() {
        flags.set(ShapeFlags::NO_STROKE, true);
    }

    let font_sz_100 = ((font_pt * 100.0).round() as u32).clamp(700, 3600);
    let mut styled_paras: Vec<ParagraphModel> = paragraphs.to_vec();
    for p in &mut styled_paras {
        p.p_style.align = TextAlign::Center;
        p.p_style.p_mask.set(pptx5_model::ParaPropMask::ALIGN);
        for r in &mut p.runs {
            if r.style.color.is_none() {
                r.style.color = Some(text_fg);
                r.style.mask.set(RunPropMask::COLOR);
            }
            if !r.style.mask.has(RunPropMask::FONT_SIZE) {
                r.style.font_size_hundredths_pt = font_sz_100;
                r.style.mask.set(RunPropMask::FONT_SIZE);
            }
        }
    }
    if styled_paras.is_empty() {
        styled_paras.push(ParagraphModel {
            level: 0,
            p_style: TextLevelStyle {
                align: TextAlign::Center,
                p_mask: pptx5_model::ParaPropMask(pptx5_model::ParaPropMask::ALIGN),
                ..Default::default()
            },
            end_rpr: None,
            runs: vec![TextRunModel {
                text: String::new(),
                is_line_break: false,
                field_type: None,
                style: RunStylePatch::default(),
                math_ast: None,
            }],
        });
    }

    let stroke = stroke_color.map(|sc| StrokeStyle {
        color: sc,
        alpha: 255,
        width: Emu(19_050),
        dash: DashPreset::Solid,
        head_end: ArrowEndKind::None,
        tail_end: ArrowEndKind::None,
    });

    RawSceneNode::leaf(RawShapeStyle {
        id: shape_id,
        name,
        prop_mask: mask,
        flags,
        placeholder: None,
        xfrm: Some(Transform2D {
            x: Emu(x),
            y: Emu(y),
            cx: Emu(w.max(63_500)),
            cy: Emu(h.max(63_500)),
            rot: Angle60k(0),
            flip_h: false,
            flip_v: false,
        }),
        geom: Some(GeometrySource::Preset {
            preset,
            adjustments,
        }),
        fill: Some(FillStyle::Solid {
            color: fill_color,
            alpha: fill_alpha,
        }),
        stroke,
        shadow: None,
        extra_effects: ExtraShapeEffects::default(),
        style_font_color: Some(text_fg),
        style_font_family: None,
        body_props: Some(TextBodyProps {
            l_ins: Emu(45_720),
            t_ins: Emu(38_100),
            r_ins: Emu(45_720),
            b_ins: Emu(38_100),
            anchor: TextAnchor::Middle,
            autofit: AutofitMode::Normal {
                font_scale_100k: 100_000,
                ln_spc_reduction_100k: 0,
            },
            ..TextBodyProps::default()
        }),
        lst_style: Some(Box::new(NineLevelStyleSheet::default())),
        paragraphs: styled_paras,
    })
}

fn build_connector_arrow(
    shape_id: u32,
    x0: i64,
    y0: i64,
    x1: i64,
    y1: i64,
    color: RgbColor,
    with_arrow_tail: bool,
) -> RawSceneNode {
    let mut mask = PropMask::default();
    mask.set(PropMask::XFRM | PropMask::GEOM | PropMask::FILL | PropMask::STROKE);
    let mut flags = ShapeFlags::default();
    flags.set(ShapeFlags::IS_CONNECTOR, true);

    let min_x = x0.min(x1);
    let min_y = y0.min(y1);
    let cx = (x1 - x0).abs().max(12_700);
    let cy = (y1 - y0).abs().max(12_700);

    RawSceneNode::leaf(RawShapeStyle {
        id: shape_id,
        name: format!("SmartArtConn {}", shape_id),
        prop_mask: mask,
        flags,
        placeholder: None,
        xfrm: Some(Transform2D {
            x: Emu(min_x),
            y: Emu(min_y),
            cx: Emu(cx),
            cy: Emu(cy),
            rot: Angle60k(0),
            flip_h: x1 < x0,
            flip_v: y1 < y0,
        }),
        geom: Some(GeometrySource::Preset {
            preset: PresetId::from_name("line").unwrap_or(PresetId::RECT),
            adjustments: Vec::new(),
        }),
        fill: Some(FillStyle::None),
        stroke: Some(StrokeStyle {
            color,
            alpha: 255,
            width: Emu(25_400),
            dash: DashPreset::Solid,
            head_end: ArrowEndKind::None,
            tail_end: if with_arrow_tail {
                ArrowEndKind::Triangle
            } else {
                ArrowEndKind::None
            },
        }),
        shadow: None,
        extra_effects: ExtraShapeEffects::default(),
        style_font_color: None,
        style_font_family: None,
        body_props: None,
        lst_style: None,
        paragraphs: Vec::new(),
    })
}

#[allow(clippy::too_many_arguments)]
fn layout_linear_process(
    graph: &DiagramDataGraph,
    nodes: &[usize],
    spec: &SmartArtLayoutSpec,
    solved: &SolvedConstraintValues,
    palette: &[(RgbColor, u8)],
    text_fg: RgbColor,
    total_w: i64,
    total_h: i64,
    next_id: &mut u32,
    out: &mut Vec<RawSceneNode>,
) {
    let n = nodes.len();
    let pad_x = (total_w as f64 * 0.03) as i64;
    let usable_w = (total_w - 2 * pad_x).max(457_200);
    let gap = ((usable_w as f64 * solved.sib_sp_ratio) / (n.max(2) as f64))
        .round()
        .clamp(45_720.0, 320_000.0) as i64;
    let box_w = ((usable_w - gap * ((n.saturating_sub(1)) as i64)) / (n as i64)).max(152_400);
    let box_h = ((total_h as f64) * solved.box_h_ratio.clamp(0.45, 0.85)).round() as i64;
    let box_y = (total_h - box_h) / 2;

    for (i, &pt_idx) in nodes.iter().enumerate() {
        let (clr, alpha) = palette[i % palette.len()];
        let bx = pad_x + (i as i64) * (box_w + gap);
        let id = *next_id;
        *next_id += 1;
        out.push(build_smartart_box_shape(
            id,
            format!("SmartArtNode {}", i + 1),
            bx,
            box_y,
            box_w,
            box_h,
            spec.node_preset,
            Vec::new(),
            clr,
            alpha,
            Some(RgbColor::WHITE),
            &graph.points[pt_idx].paragraphs,
            text_fg,
            solved.prim_font_pt,
        ));
        if spec.show_connectors && i + 1 < n && gap >= 45_720 {
            let cid = *next_id;
            *next_id += 1;
            let cy_mid = box_y + box_h / 2;
            out.push(build_connector_arrow(
                cid,
                bx + box_w + 9_525,
                cy_mid,
                bx + box_w + gap - 9_525,
                cy_mid,
                clr,
                true,
            ));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn layout_chevron_steps(
    graph: &DiagramDataGraph,
    nodes: &[usize],
    solved: &SolvedConstraintValues,
    palette: &[(RgbColor, u8)],
    text_fg: RgbColor,
    total_w: i64,
    total_h: i64,
    next_id: &mut u32,
    out: &mut Vec<RawSceneNode>,
) {
    let n = nodes.len();
    let pad_x = (total_w as f64 * 0.03) as i64;
    let usable_w = (total_w - 2 * pad_x).max(457_200);
    let step_w = (usable_w / (n as i64)).max(152_400);
    let chev_w = ((step_w as f64) * 1.06).round() as i64;
    let chev_h = ((total_h as f64) * 0.64).round() as i64;
    let chev_y = (total_h - chev_h) / 2;
    let preset = PresetId::from_name("chevron")
        .unwrap_or(PresetId::from_name("homePlate").unwrap_or(PresetId::RECT));

    for (i, &pt_idx) in nodes.iter().enumerate() {
        let (clr, alpha) = palette[i % palette.len()];
        let bx = pad_x + (i as i64) * step_w;
        let id = *next_id;
        *next_id += 1;
        out.push(build_smartart_box_shape(
            id,
            format!("ChevronNode {}", i + 1),
            bx,
            chev_y,
            chev_w.min(total_w - bx - pad_x / 2),
            chev_h,
            preset,
            Vec::new(),
            clr,
            alpha,
            Some(RgbColor::WHITE),
            &graph.points[pt_idx].paragraphs,
            text_fg,
            solved.prim_font_pt,
        ));
    }
}

#[allow(clippy::too_many_arguments)]
fn layout_snake_flow(
    graph: &DiagramDataGraph,
    nodes: &[usize],
    spec: &SmartArtLayoutSpec,
    solved: &SolvedConstraintValues,
    palette: &[(RgbColor, u8)],
    text_fg: RgbColor,
    total_w: i64,
    total_h: i64,
    next_id: &mut u32,
    out: &mut Vec<RawSceneNode>,
) {
    let n = nodes.len();
    let cols = spec.snake_cols.max(2).min(n.max(2));
    let rows = n.div_ceil(cols);
    let pad_x = (total_w as f64 * 0.04) as i64;
    let pad_y = (total_h as f64 * 0.06) as i64;
    let gap_x = (total_w as f64 * 0.04) as i64;
    let gap_y = (total_h as f64 * 0.08) as i64;
    let box_w = ((total_w - 2 * pad_x - gap_x * ((cols - 1) as i64)) / (cols as i64)).max(152_400);
    let box_h = ((total_h - 2 * pad_y - gap_y * ((rows.saturating_sub(1)) as i64)) / (rows as i64))
        .max(127_000);

    let mut centers: Vec<(i64, i64, i64, i64, RgbColor)> = Vec::with_capacity(n);
    for (i, &pt_idx) in nodes.iter().enumerate() {
        let r = i / cols;
        let c_raw = i % cols;
        let c = if r % 2 == 0 { c_raw } else { cols - 1 - c_raw };
        let bx = pad_x + (c as i64) * (box_w + gap_x);
        let by = pad_y + (r as i64) * (box_h + gap_y);
        let (clr, alpha) = palette[i % palette.len()];
        let id = *next_id;
        *next_id += 1;
        out.push(build_smartart_box_shape(
            id,
            format!("SnakeNode {}", i + 1),
            bx,
            by,
            box_w,
            box_h,
            spec.node_preset,
            Vec::new(),
            clr,
            alpha,
            Some(RgbColor::WHITE),
            &graph.points[pt_idx].paragraphs,
            text_fg,
            solved.prim_font_pt,
        ));
        centers.push((bx, by, box_w, box_h, clr));
    }

    for w in centers.windows(2) {
        let (x0, y0, bw, bh, clr) = w[0];
        let (x1, y1, _, _, _) = w[1];
        let cid = *next_id;
        *next_id += 1;
        if y0 == y1 {
            if x1 > x0 {
                out.push(build_connector_arrow(
                    cid,
                    x0 + bw,
                    y0 + bh / 2,
                    x1,
                    y1 + bh / 2,
                    clr,
                    true,
                ));
            } else {
                out.push(build_connector_arrow(
                    cid,
                    x0,
                    y0 + bh / 2,
                    x1 + bw,
                    y1 + bh / 2,
                    clr,
                    true,
                ));
            }
        } else {
            out.push(build_connector_arrow(
                cid,
                x0 + bw / 2,
                y0 + bh,
                x1 + bw / 2,
                y1,
                clr,
                true,
            ));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn layout_radial_cycle(
    graph: &DiagramDataGraph,
    nodes: &[usize],
    spec: &SmartArtLayoutSpec,
    solved: &SolvedConstraintValues,
    palette: &[(RgbColor, u8)],
    text_fg: RgbColor,
    total_w: i64,
    total_h: i64,
    next_id: &mut u32,
    out: &mut Vec<RawSceneNode>,
) {
    let n = nodes.len();
    let cx = (total_w as f64) * 0.5;
    let cy = (total_h as f64) * 0.5;
    let min_dim = (total_w.min(total_h)) as f64;
    let box_sz = (min_dim / ((n as f64) * 0.65).max(2.6)).clamp(228_600.0, min_dim * 0.34);
    let rx = ((total_w as f64) * 0.34).max(box_sz * 0.8);
    let ry = ((total_h as f64) * 0.33).max(box_sz * 0.7);

    let mut pts_xy: Vec<(i64, i64, RgbColor)> = Vec::with_capacity(n);
    for (i, &pt_idx) in nodes.iter().enumerate() {
        let ang = -PI * 0.5 + (2.0 * PI * (i as f64)) / (n as f64);
        let px = (cx + rx * ang.cos() - box_sz * 0.55).round() as i64;
        let py = (cy + ry * ang.sin() - box_sz * 0.42).round() as i64;
        let bw = (box_sz * 1.10).round() as i64;
        let bh = (box_sz * 0.84).round() as i64;
        let (clr, alpha) = palette[i % palette.len()];
        let id = *next_id;
        *next_id += 1;
        out.push(build_smartart_box_shape(
            id,
            format!("CycleNode {}", i + 1),
            px,
            py,
            bw,
            bh,
            spec.node_preset,
            Vec::new(),
            clr,
            alpha,
            Some(RgbColor::WHITE),
            &graph.points[pt_idx].paragraphs,
            text_fg,
            solved.prim_font_pt * 0.9,
        ));
        pts_xy.push((px + bw / 2, py + bh / 2, clr));
    }

    if n >= 2 {
        for i in 0..n {
            let (x0, y0, clr) = pts_xy[i];
            let (x1, y1, _) = pts_xy[(i + 1) % n];
            let dx = (x1 - x0) as f64;
            let dy = (y1 - y0) as f64;
            let sx = (x0 as f64 + dx * 0.28).round() as i64;
            let sy = (y0 as f64 + dy * 0.28).round() as i64;
            let ex = (x0 as f64 + dx * 0.72).round() as i64;
            let ey = (y0 as f64 + dy * 0.72).round() as i64;
            let cid = *next_id;
            *next_id += 1;
            out.push(build_connector_arrow(cid, sx, sy, ex, ey, clr, true));
        }
    }
}

fn measure_subtree_leaves(graph: &DiagramDataGraph, u: usize) -> usize {
    let ch = &graph.points[u].children;
    if ch.is_empty() {
        return 1;
    }
    ch.iter()
        .map(|&c| measure_subtree_leaves(graph, c))
        .sum::<usize>()
        .max(1)
}

#[allow(clippy::too_many_arguments)]
fn layout_hierarchy_org_chart(
    graph: &DiagramDataGraph,
    spec: &SmartArtLayoutSpec,
    solved: &SolvedConstraintValues,
    palette: &[(RgbColor, u8)],
    text_fg: RgbColor,
    total_w: i64,
    total_h: i64,
    next_id: &mut u32,
    out: &mut Vec<RawSceneNode>,
) {
    let levels = graph.max_depth.max(1);
    let pad_x = (total_w as f64 * 0.04) as i64;
    let pad_y = (total_h as f64 * 0.06) as i64;
    let usable_w = (total_w - 2 * pad_x).max(457_200);
    let usable_h = (total_h - 2 * pad_y).max(457_200);
    let level_pitch = usable_h / (levels as i64);
    let box_h = ((level_pitch as f64) * 0.58)
        .round()
        .clamp(114_300.0, 762_000.0) as i64;

    let total_leaves: usize = graph
        .root_indices
        .iter()
        .map(|&r| measure_subtree_leaves(graph, r))
        .sum::<usize>()
        .max(1);

    let leaf_slot_w = usable_w / (total_leaves as i64);
    let box_w = ((leaf_slot_w as f64) * 0.80)
        .round()
        .clamp(152_400.0, 1_828_800.0) as i64;

    let mut cur_leaf_x = pad_x;
    for &root_idx in &graph.root_indices {
        let leaves = measure_subtree_leaves(graph, root_idx);
        let span_w = (leaves as i64) * leaf_slot_w;
        emit_hierarchy_subtree(
            graph,
            root_idx,
            0,
            cur_leaf_x,
            span_w,
            pad_y,
            level_pitch,
            box_w,
            box_h,
            spec.node_preset,
            solved.prim_font_pt,
            palette,
            text_fg,
            next_id,
            out,
        );
        cur_leaf_x += span_w;
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_hierarchy_subtree(
    graph: &DiagramDataGraph,
    u: usize,
    level: usize,
    span_x: i64,
    span_w: i64,
    pad_y: i64,
    level_pitch: i64,
    box_w: i64,
    box_h: i64,
    preset: PresetId,
    font_pt: f64,
    palette: &[(RgbColor, u8)],
    text_fg: RgbColor,
    next_id: &mut u32,
    out: &mut Vec<RawSceneNode>,
) {
    let bx = span_x + (span_w - box_w) / 2;
    let by = pad_y + (level as i64) * level_pitch;
    let (clr, alpha) = palette[level % palette.len()];
    let id = *next_id;
    *next_id += 1;
    out.push(build_smartart_box_shape(
        id,
        format!("OrgNode {}", u),
        bx,
        by,
        box_w,
        box_h,
        preset,
        Vec::new(),
        clr,
        alpha,
        Some(RgbColor::WHITE),
        &graph.points[u].paragraphs,
        text_fg,
        (font_pt - (level as f64) * 1.5).max(9.0),
    ));

    let p_mid_x = bx + box_w / 2;
    let p_bot_y = by + box_h;

    for (ai, &asst_idx) in graph.points[u].assistants.iter().enumerate() {
        let ay = p_bot_y + 25_400 + (ai as i64) * (box_h * 3 / 4);
        let ax = p_mid_x + 57_150;
        let aid = *next_id;
        *next_id += 1;
        let (aclr, aalpha) = palette[(level + 1) % palette.len()];
        out.push(build_smartart_box_shape(
            aid,
            format!("OrgAsst {}", asst_idx),
            ax,
            ay,
            (box_w * 4 / 5).max(127_000),
            (box_h * 3 / 4).max(95_250),
            preset,
            Vec::new(),
            aclr,
            aalpha,
            Some(RgbColor::WHITE),
            &graph.points[asst_idx].paragraphs,
            text_fg,
            (font_pt - 2.0).max(8.5),
        ));
        let cid = *next_id;
        *next_id += 1;
        out.push(build_connector_arrow(
            cid,
            p_mid_x,
            p_bot_y,
            ax,
            ay + box_h * 3 / 8,
            clr,
            false,
        ));
    }

    let children = &graph.points[u].children;
    if children.is_empty() {
        return;
    }

    let total_ch_leaves: usize = children
        .iter()
        .map(|&c| measure_subtree_leaves(graph, c))
        .sum::<usize>()
        .max(1);
    let bus_y = by + box_h + (level_pitch - box_h) / 2;
    let stem_id = *next_id;
    *next_id += 1;
    out.push(build_connector_arrow(
        stem_id, p_mid_x, p_bot_y, p_mid_x, bus_y, clr, false,
    ));

    let mut ch_x = span_x;
    let mut first_mid = p_mid_x;
    let mut last_mid = p_mid_x;
    let child_top_y = pad_y + ((level + 1) as i64) * level_pitch;

    for (ci, &ch_idx) in children.iter().enumerate() {
        let ch_leaves = measure_subtree_leaves(graph, ch_idx);
        let ch_w = (span_w * (ch_leaves as i64)) / (total_ch_leaves as i64);
        let ch_mid = ch_x + ch_w / 2;
        if ci == 0 {
            first_mid = ch_mid;
        }
        last_mid = ch_mid;

        let drop_id = *next_id;
        *next_id += 1;
        out.push(build_connector_arrow(
            drop_id,
            ch_mid,
            bus_y,
            ch_mid,
            child_top_y,
            clr,
            false,
        ));

        emit_hierarchy_subtree(
            graph,
            ch_idx,
            level + 1,
            ch_x,
            ch_w,
            pad_y,
            level_pitch,
            box_w.min((ch_w * 4 / 5).max(127_000)),
            box_h,
            preset,
            font_pt,
            palette,
            text_fg,
            next_id,
            out,
        );
        ch_x += ch_w;
    }

    if children.len() >= 2 && last_mid > first_mid {
        let bus_id = *next_id;
        *next_id += 1;
        out.push(build_connector_arrow(
            bus_id, first_mid, bus_y, last_mid, bus_y, clr, false,
        ));
    }
}

#[allow(clippy::too_many_arguments)]
fn layout_pyramid_stack(
    graph: &DiagramDataGraph,
    nodes: &[usize],
    solved: &SolvedConstraintValues,
    palette: &[(RgbColor, u8)],
    text_fg: RgbColor,
    total_w: i64,
    total_h: i64,
    next_id: &mut u32,
    out: &mut Vec<RawSceneNode>,
) {
    let n = nodes.len();
    let pad_y = (total_h as f64 * 0.05) as i64;
    let gap_y = 25_400i64;
    let tier_h =
        ((total_h - 2 * pad_y - gap_y * ((n.saturating_sub(1)) as i64)) / (n as i64)).max(114_300);
    let max_w = ((total_w as f64) * 0.86).round() as i64;
    let preset = PresetId::from_name("trapezoid").unwrap_or(PresetId::RECT);

    for (i, &pt_idx) in nodes.iter().enumerate() {
        let bot_frac = ((i + 1) as f64) / (n as f64);
        let tier_w = (((max_w as f64) * (0.22 + 0.78 * bot_frac)).round() as i64).max(228_600);
        let bx = (total_w - tier_w) / 2;
        let by = pad_y + (i as i64) * (tier_h + gap_y);
        let (clr, alpha) = palette[i % palette.len()];
        let id = *next_id;
        *next_id += 1;
        out.push(build_smartart_box_shape(
            id,
            format!("PyramidTier {}", i + 1),
            bx,
            by,
            tier_w,
            tier_h,
            preset,
            vec![("adj".to_string(), 22_000)],
            clr,
            alpha,
            Some(RgbColor::WHITE),
            &graph.points[pt_idx].paragraphs,
            text_fg,
            solved.prim_font_pt,
        ));
    }
}

#[allow(clippy::too_many_arguments)]
fn layout_matrix_grid(
    graph: &DiagramDataGraph,
    nodes: &[usize],
    spec: &SmartArtLayoutSpec,
    solved: &SolvedConstraintValues,
    palette: &[(RgbColor, u8)],
    text_fg: RgbColor,
    total_w: i64,
    total_h: i64,
    next_id: &mut u32,
    out: &mut Vec<RawSceneNode>,
) {
    let n = nodes.len();
    let cols = ((n as f64).sqrt().ceil() as usize).max(2);
    let rows = n.div_ceil(cols);
    let pad_x = (total_w as f64 * 0.06) as i64;
    let pad_y = (total_h as f64 * 0.06) as i64;
    let gap = 76_200i64;
    let cell_w = ((total_w - 2 * pad_x - gap * ((cols - 1) as i64)) / (cols as i64)).max(152_400);
    let cell_h = ((total_h - 2 * pad_y - gap * ((rows.saturating_sub(1)) as i64)) / (rows as i64))
        .max(152_400);

    for (i, &pt_idx) in nodes.iter().enumerate() {
        let r = i / cols;
        let c = i % cols;
        let bx = pad_x + (c as i64) * (cell_w + gap);
        let by = pad_y + (r as i64) * (cell_h + gap);
        let (clr, alpha) = palette[i % palette.len()];
        let id = *next_id;
        *next_id += 1;
        out.push(build_smartart_box_shape(
            id,
            format!("MatrixQuad {}", i + 1),
            bx,
            by,
            cell_w,
            cell_h,
            spec.node_preset,
            Vec::new(),
            clr,
            alpha,
            Some(RgbColor::WHITE),
            &graph.points[pt_idx].paragraphs,
            text_fg,
            solved.prim_font_pt,
        ));
    }
}

#[allow(clippy::too_many_arguments)]
fn layout_venn_rings(
    graph: &DiagramDataGraph,
    nodes: &[usize],
    solved: &SolvedConstraintValues,
    palette: &[(RgbColor, u8)],
    text_fg: RgbColor,
    total_w: i64,
    total_h: i64,
    next_id: &mut u32,
    out: &mut Vec<RawSceneNode>,
) {
    let n = nodes.len();
    let cx = (total_w as f64) * 0.5;
    let cy = (total_h as f64) * 0.5;
    let min_dim = (total_w.min(total_h)) as f64;
    let diam = (min_dim * 0.54).clamp(228_600.0, min_dim * 0.72);
    let offset_r = diam * 0.34;

    for (i, &pt_idx) in nodes.iter().enumerate() {
        let (px, py) = if n == 2 {
            let dir = if i == 0 { -1.0 } else { 1.0 };
            (cx + dir * offset_r - diam * 0.5, cy - diam * 0.5)
        } else {
            let ang = -PI * 0.5 + (2.0 * PI * (i as f64)) / (n.max(1) as f64);
            (
                cx + offset_r * ang.cos() - diam * 0.5,
                cy + offset_r * ang.sin() - diam * 0.5,
            )
        };
        let (clr, _) = palette[i % palette.len()];
        let id = *next_id;
        *next_id += 1;
        out.push(build_smartart_box_shape(
            id,
            format!("VennCircle {}", i + 1),
            px.round() as i64,
            py.round() as i64,
            diam.round() as i64,
            diam.round() as i64,
            PresetId::from_name("ellipse").unwrap_or(PresetId::RECT),
            Vec::new(),
            clr,
            152,
            Some(RgbColor::WHITE),
            &graph.points[pt_idx].paragraphs,
            text_fg,
            solved.prim_font_pt,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pptx5_model::ThemePalette;
    use pptx5_xml::parse_xml;

    #[test]
    fn native_smartart_engine_synthesizes_all_8_diagram_families_without_cached_drawing() {
        let data_xml = r#"<dgm:dataModel xmlns:dgm="http://schemas.openxmlformats.org/drawingml/2006/diagram" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">
            <dgm:ptLst>
                <dgm:pt modelId="0" type="doc"/>
                <dgm:pt modelId="1"><dgm:t><a:p><a:r><a:t>CEO</a:t></a:r></a:p></dgm:t></dgm:pt>
                <dgm:pt modelId="2"><dgm:t><a:p><a:r><a:t>CTO</a:t></a:r></a:p></dgm:t></dgm:pt>
                <dgm:pt modelId="3"><dgm:t><a:p><a:r><a:t>CFO</a:t></a:r></a:p></dgm:t></dgm:pt>
                <dgm:pt modelId="4" type="asst"><dgm:t><a:p><a:r><a:t>EA</a:t></a:r></a:p></dgm:t></dgm:pt>
            </dgm:ptLst>
            <dgm:cxnLst>
                <dgm:cxn modelId="c0" srcId="0" destId="1" srcOrd="0"/>
                <dgm:cxn modelId="c1" srcId="1" destId="2" srcOrd="0"/>
                <dgm:cxn modelId="c2" srcId="1" destId="3" srcOrd="1"/>
                <dgm:cxn modelId="c3" srcId="1" destId="4" srcOrd="2"/>
            </dgm:cxnLst>
        </dgm:dataModel>"#;
        let data_doc = parse_xml(data_xml).expect("dataModel xml");
        let theme = ThemePalette::default();
        let cmap = BTreeMap::new();
        let xfrm = Transform2D {
            x: Emu(457_200),
            y: Emu(457_200),
            cx: Emu(7_315_200),
            cy: Emu(4_572_000),
            rot: Angle60k(0),
            flip_h: false,
            flip_v: false,
        };

        for layout_uid in [
            "urn:microsoft.com/office/officeart/2005/8/layout/orgChart1",
            "urn:microsoft.com/office/officeart/2005/8/layout/hProcess7",
            "urn:microsoft.com/office/officeart/2005/8/layout/chevron1",
            "urn:microsoft.com/office/officeart/2005/8/layout/bendingProcess2",
            "urn:microsoft.com/office/officeart/2005/8/layout/cycle1",
            "urn:microsoft.com/office/officeart/2005/8/layout/pyramid1",
            "urn:microsoft.com/office/officeart/2005/8/layout/matrix1",
            "urn:microsoft.com/office/officeart/2005/8/layout/venn1",
        ] {
            let lo_xml = format!(
                "<dgm:layoutDef xmlns:dgm=\"http://schemas.openxmlformats.org/drawingml/2006/diagram\" uniqueId=\"{}\"><dgm:layoutNode><dgm:constrLst><dgm:constr type=\"primFontSz\" val=\"14\"/></dgm:constrLst></dgm:layoutNode></dgm:layoutDef>",
                layout_uid
            );
            let lo_doc = parse_xml(&lo_xml).expect("layoutDef xml");
            let grp = compile_smartart_diagram(
                &data_doc.root,
                Some(&lo_doc.root),
                None,
                50,
                "Diagram",
                ShapeFlags::default(),
                xfrm,
                &theme,
                &cmap,
            )
            .expect("synthesized group");
            assert!(grp.children.len() >= 4, "failed on {}", layout_uid);
        }
    }
}
