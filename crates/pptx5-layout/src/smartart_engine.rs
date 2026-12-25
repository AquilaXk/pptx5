use crate::smartart_algorithms::{
    equalize_smartart_font_sizes, solve_smartart_layout, DiagramColorCycleMode,
    PlacedSmartArtShape, SmartArtFamily, SmartArtInputNode, SmartArtShapeRole,
};
use pptx5_geom::PresetId;
use pptx5_model::{
    parse_paragraphs, resolve_color_with_ph, Angle60k, ArrowEndKind, AutofitMode, DashPreset, Emu,
    ExtraShapeEffects, FillStyle, GeometrySource, NineLevelStyleSheet, ParagraphModel, PropMask,
    RawGroupNode, RawSceneNode, RawShapeStyle, RgbColor, RunPropMask, RunStylePatch, ShapeFlags,
    StrokeStyle, TextAlign, TextAnchor, TextBodyProps, TextLevelStyle, TextRunModel, Transform2D,
};
use pptx5_xml::XmlElement;
use std::collections::{BTreeMap, HashMap};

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
    pub fill_override: Option<(RgbColor, u8)>,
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
            let fill_override = pt.find_child("spPr").and_then(|sp| {
                sp.find_child("solidFill")
                    .and_then(|sf| resolve_color_with_ph(sf, theme, color_map, None))
            });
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
                fill_override,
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
            for (idx, pt) in points.iter().enumerate() {
                if pt.kind == DiagramPointKind::Node {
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
    pub resolved_family: SmartArtFamily,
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
            resolved_family: SmartArtFamily::VerticalList,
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
            let alg_hints: Vec<&str> = alg_counts.keys().map(|s| s.as_str()).collect();
            let classify_key = if spec.category.is_empty() {
                spec.unique_id.clone()
            } else {
                format!("{} {}", spec.unique_id, spec.category)
            };
            spec.resolved_family = SmartArtFamily::classify(&classify_key, &alg_hints);
            if spec.resolved_family == SmartArtFamily::VerticalList
                && (uid_low.contains("process") || cat_low.contains("process"))
            {
                spec.resolved_family = SmartArtFamily::ChevronProcess;
            }

            if alg_counts.contains_key("hierChild")
                || alg_counts.contains_key("hierRoot")
                || cat_low.contains("hierarchy")
                || uid_low.contains("orgchart")
                || uid_low.contains("hier")
            {
                spec.family = SmartArtAlgorithmFamily::HierarchyTree;
                spec.resolved_family = SmartArtFamily::HierarchyOrgChart;
                spec.show_connectors = true;
            } else if uid_low.contains("funnel") || cat_low.contains("funnel") {
                spec.family = SmartArtAlgorithmFamily::PyramidStack;
                spec.resolved_family = SmartArtFamily::FunnelStack;
                spec.node_preset = PresetId::from_name("trapezoid").unwrap_or(PresetId::RECT);
            } else if alg_counts.contains_key("pyra")
                || cat_low.contains("pyramid")
                || uid_low.contains("pyramid")
            {
                spec.family = SmartArtAlgorithmFamily::PyramidStack;
                spec.resolved_family = SmartArtFamily::PyramidStack;
                spec.node_preset = PresetId::from_name("trapezoid").unwrap_or(PresetId::RECT);
            } else if uid_low.contains("timeline") || uid_low.contains("milestone") {
                spec.family = SmartArtAlgorithmFamily::LinearProcess;
                spec.resolved_family = SmartArtFamily::TimelineSpine;
            } else if uid_low.contains("radial") || uid_low.contains("target") {
                spec.family = SmartArtAlgorithmFamily::RadialCycle;
                spec.resolved_family = SmartArtFamily::RadialHub;
            } else if alg_counts.contains_key("cycle")
                || cat_low.contains("cycle")
                || uid_low.contains("cycle")
            {
                if uid_low.contains("venn") {
                    spec.family = SmartArtAlgorithmFamily::VennRings;
                    spec.resolved_family = SmartArtFamily::VennOverlap;
                    spec.node_preset = PresetId::from_name("ellipse").unwrap_or(PresetId::RECT);
                } else {
                    spec.family = SmartArtAlgorithmFamily::RadialCycle;
                    spec.resolved_family = SmartArtFamily::CycleOrbit;
                }
            } else if uid_low.contains("venn") {
                spec.family = SmartArtAlgorithmFamily::VennRings;
                spec.resolved_family = SmartArtFamily::VennOverlap;
                spec.node_preset = PresetId::from_name("ellipse").unwrap_or(PresetId::RECT);
            } else if uid_low.contains("matrix")
                || cat_low.contains("matrix")
                || uid_low.contains("hexagon")
            {
                spec.family = SmartArtAlgorithmFamily::MatrixGrid;
                spec.resolved_family = SmartArtFamily::MatrixQuadrant;
            } else if alg_counts.contains_key("snake")
                || uid_low.contains("snake")
                || uid_low.contains("bending")
            {
                if !has_conn && (cat_low.contains("list") || uid_low.ends_with("/default")) {
                    spec.family = SmartArtAlgorithmFamily::MatrixGrid;
                    spec.resolved_family = SmartArtFamily::MatrixQuadrant;
                } else {
                    spec.family = SmartArtAlgorithmFamily::SnakeFlow;
                    spec.resolved_family = SmartArtFamily::BendingSnakeProcess;
                    spec.snake_cols = if flat_count <= 4 { 2 } else { 3 };
                }
            } else if uid_low.contains("chevron") {
                spec.family = SmartArtAlgorithmFamily::ChevronSteps;
                spec.resolved_family = SmartArtFamily::ChevronProcess;
                spec.node_preset = PresetId::from_name("chevron")
                    .unwrap_or(PresetId::from_name("homePlate").unwrap_or(PresetId::RECT));
            } else {
                spec.family = SmartArtAlgorithmFamily::LinearProcess;
            }
        } else if graph.max_depth >= 2 && graph.root_indices.len() <= 2 {
            let has_branching = graph.points.iter().any(|p| !p.children.is_empty());
            if has_branching {
                spec.family = SmartArtAlgorithmFamily::HierarchyTree;
                spec.resolved_family = SmartArtFamily::HierarchyOrgChart;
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
        let extract_fill_list = |sd: &XmlElement| -> Vec<(RgbColor, u8)> {
            let mut cols = Vec::new();
            if let Some(fl) = sd.find_child("fillClrLst") {
                for clr_child in fl.child_elements() {
                    let mut wrap = XmlElement::new("w");
                    wrap.children
                        .push(pptx5_xml::XmlNode::Element(clr_child.clone()));
                    if let Some(ca) = resolve_color_with_ph(&wrap, theme, color_map, None) {
                        cols.push(ca);
                    }
                }
            }
            cols
        };
        // Prefer primary data-node color definitions (`node1`, `vennNode1`) over `node0`
        // (which is often a neutral/outline accent in colorful styles) and collect multi-node accents.
        let mut style_labels: Vec<(&str, Vec<(RgbColor, u8)>)> = Vec::new();
        for sd in root.child_elements() {
            if sd.local_name() == "styleLbl" {
                let name = sd.attr("name").unwrap_or("");
                let cols = extract_fill_list(sd);
                if !cols.is_empty() {
                    style_labels.push((name, cols));
                }
            }
        }
        // Collect `node1`, `node2`, `node3`, `node4` if they form a multi-color sequence
        let mut numbered: Vec<(RgbColor, u8)> = Vec::new();
        for target in ["node1", "node2", "node3", "node4", "node5", "node6"] {
            if let Some((_, cols)) = style_labels.iter().find(|(n, _)| *n == target) {
                for &c in cols {
                    if !numbered.contains(&c) {
                        numbered.push(c);
                    }
                }
            }
        }
        if numbered.len() >= 2 {
            palette = numbered;
        } else if let Some((_, cols)) = style_labels.iter().find(|(n, _)| *n == "node1") {
            palette = cols.clone();
        } else if let Some((_, cols)) = style_labels.first() {
            palette = cols.clone();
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

fn parse_diagram_color_cycle_mode(colors_root: Option<&XmlElement>) -> DiagramColorCycleMode {
    let Some(root) = colors_root else {
        return DiagramColorCycleMode::Cycle;
    };
    for sd in root.child_elements() {
        if sd.local_name() == "styleLbl" {
            if let Some(fl) = sd.find_child("fillClrLst") {
                return match fl.attr("meth") {
                    Some("span") => DiagramColorCycleMode::Span,
                    Some("repeat") => DiagramColorCycleMode::Repeat,
                    _ => DiagramColorCycleMode::Cycle,
                };
            }
        }
    }
    DiagramColorCycleMode::Cycle
}

fn paragraphs_plain_text(paragraphs: &[ParagraphModel]) -> String {
    let mut lines = Vec::new();
    for p in paragraphs {
        let mut line = String::new();
        for r in &p.runs {
            line.push_str(&r.text);
        }
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            lines.push(trimmed.to_string());
        }
    }
    lines.join("\n")
}

fn build_input_node_tree(
    graph: &DiagramDataGraph,
    pt_idx: usize,
    visited: &mut [bool],
    depth: usize,
) -> Option<SmartArtInputNode> {
    if pt_idx >= graph.points.len() || visited[pt_idx] || depth > 32 {
        return None;
    }
    visited[pt_idx] = true;
    let pt = &graph.points[pt_idx];
    let id = if pt.model_id.is_empty() {
        format!("pt_{}", pt_idx)
    } else {
        pt.model_id.clone()
    };
    let label = paragraphs_plain_text(&pt.paragraphs);
    let mut children = Vec::new();
    for &asst_idx in &pt.assistants {
        if let Some(mut node) = build_input_node_tree(graph, asst_idx, visited, depth + 1) {
            node.is_assistant = true;
            children.push(node);
        }
    }
    for &ch_idx in &pt.children {
        if let Some(node) = build_input_node_tree(graph, ch_idx, visited, depth + 1) {
            children.push(node);
        }
    }
    Some(SmartArtInputNode {
        id,
        label,
        sub_labels: Vec::new(),
        children,
        is_assistant: pt.kind == DiagramPointKind::Assistant,
    })
}

fn collect_flat_input_nodes(
    graph: &DiagramDataGraph,
    indices: &[usize],
    visited: &mut [bool],
    out: &mut Vec<SmartArtInputNode>,
) {
    for &idx in indices {
        if idx >= graph.points.len() || visited[idx] {
            continue;
        }
        visited[idx] = true;
        let pt = &graph.points[idx];
        let id = if pt.model_id.is_empty() {
            format!("pt_{}", idx)
        } else {
            pt.model_id.clone()
        };
        let label = paragraphs_plain_text(&pt.paragraphs);
        if matches!(
            pt.kind,
            DiagramPointKind::Node | DiagramPointKind::Assistant
        ) {
            out.push(SmartArtInputNode {
                id,
                label,
                sub_labels: Vec::new(),
                children: Vec::new(),
                is_assistant: pt.kind == DiagramPointKind::Assistant,
            });
        }
        collect_flat_input_nodes(graph, &pt.assistants, visited, out);
        collect_flat_input_nodes(graph, &pt.children, visited, out);
    }
}

fn placed_shape_to_raw_nodes(
    placed: &PlacedSmartArtShape,
    spec: &SmartArtLayoutSpec,
    rich_paragraphs: &HashMap<String, &[ParagraphModel]>,
    fill_overrides: &HashMap<String, (RgbColor, u8)>,
    max_font_100pt: u32,
    next_id: &mut u32,
    out: &mut Vec<RawSceneNode>,
) {
    if placed.role == SmartArtShapeRole::ConnectorArrow && !spec.show_connectors {
        return;
    }
    if placed.role == SmartArtShapeRole::ConnectorElbow && placed.custom_points_emu.len() >= 2 {
        let clr = placed.stroke_color.unwrap_or(placed.fill_color);
        for seg in placed.custom_points_emu.windows(2) {
            let (x0, y0) = seg[0];
            let (x1, y1) = seg[1];
            if x0 == x1 && y0 == y1 {
                continue;
            }
            let cid = *next_id;
            *next_id = next_id.wrapping_add(1);
            out.push(build_connector_arrow(cid, x0, y0, x1, y1, clr, false));
        }
        return;
    }

    let mut preset = PresetId::from_name(placed.preset).unwrap_or(PresetId::RECT);
    if placed.role == SmartArtShapeRole::PrimaryNode
        && placed.preset == "roundRect"
        && spec.node_preset != PresetId::from_name("roundRect").unwrap_or(PresetId::RECT)
    {
        preset = spec.node_preset;
    }

    let (fill_color, fill_alpha) = fill_overrides
        .get(&placed.node_id)
        .copied()
        .unwrap_or((placed.fill_color, placed.fill_alpha));

    let mut adjustments = Vec::new();
    if placed.preset == "trapezoid" {
        adjustments.push(("adj".to_string(), 22_000));
    }

    let eff_font_100pt = placed.font_size_100pt.min(max_font_100pt).clamp(700, 3600);
    let paragraphs = match rich_paragraphs.get(&placed.node_id) {
        Some(orig) if !orig.is_empty() => orig.to_vec(),
        _ => {
            if placed.text.trim().is_empty() {
                Vec::new()
            } else {
                placed
                    .text
                    .lines()
                    .map(|line| ParagraphModel {
                        level: 0,
                        p_style: TextLevelStyle {
                            align: TextAlign::Center,
                            p_mask: pptx5_model::ParaPropMask(pptx5_model::ParaPropMask::ALIGN),
                            ..Default::default()
                        },
                        end_rpr: None,
                        runs: vec![TextRunModel {
                            text: line.to_string(),
                            is_line_break: false,
                            field_type: None,
                            style: RunStylePatch::default(),
                            math_ast: None,
                        }],
                    })
                    .collect()
            }
        }
    };

    let sid = *next_id;
    *next_id = next_id.wrapping_add(1);
    out.push(build_smartart_box_shape(
        sid,
        format!("SmartArt {}", placed.node_id),
        placed.xfrm,
        preset,
        adjustments,
        fill_color,
        fill_alpha,
        placed.stroke_color,
        &paragraphs,
        placed.text_color,
        (eff_font_100pt as f64) / 100.0,
    ));
}

/// Compiles a SmartArt diagram (`dgm:dataModel` + optional `dgm:layoutDef` + optional
/// `dgm:colorsDef`) directly through the unified 11-family [`solve_smartart_layout`] solver
/// whenever cached `dsp:drawing` XML is absent, empty, or invalidated.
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
    let palette_rgba = parse_diagram_colors_palette(colors_root, theme, color_map);
    let rgb_palette: Vec<RgbColor> = palette_rgba.iter().map(|&(c, _)| c).collect();
    let color_mode = parse_diagram_color_cycle_mode(colors_root);

    let total_w = gf_xfrm.cx.0.max(914_400);
    let total_h = gf_xfrm.cy.0.max(457_200);

    let mut rich_paragraphs: HashMap<String, &[ParagraphModel]> = HashMap::new();
    let mut fill_overrides: HashMap<String, (RgbColor, u8)> = HashMap::new();
    for (idx, pt) in graph.points.iter().enumerate() {
        let key = if pt.model_id.is_empty() {
            format!("pt_{}", idx)
        } else {
            pt.model_id.clone()
        };
        if pt.has_visible_text() {
            rich_paragraphs.insert(key.clone(), &pt.paragraphs);
        }
        if let Some(fo) = pt.fill_override {
            fill_overrides.insert(key, fo);
        }
    }

    let mut visited = vec![false; graph.points.len()];
    let input_roots: Vec<SmartArtInputNode> =
        if spec.resolved_family == SmartArtFamily::HierarchyOrgChart {
            graph
                .root_indices
                .iter()
                .filter_map(|&r| build_input_node_tree(&graph, r, &mut visited, 0))
                .collect()
        } else if graph.root_indices.len() == 1
            && !graph.points[graph.root_indices[0]].children.is_empty()
        {
            let mut flat = Vec::new();
            collect_flat_input_nodes(&graph, &graph.root_indices, &mut visited, &mut flat);
            flat
        } else {
            let mut roots = Vec::new();
            for &r in &graph.root_indices {
                if let Some(node) = build_input_node_tree(&graph, r, &mut visited, 0) {
                    roots.push(node);
                }
            }
            if roots.is_empty() {
                let mut flat_vis = vec![false; graph.points.len()];
                collect_flat_input_nodes(&graph, &graph.root_indices, &mut flat_vis, &mut roots);
            }
            roots
        };

    if input_roots.is_empty() {
        return None;
    }

    let mut placed = solve_smartart_layout(
        spec.resolved_family,
        &input_roots,
        total_w,
        total_h,
        &rgb_palette,
        color_mode,
    );
    if placed.is_empty() {
        return None;
    }

    let max_font_100pt = ((solved.prim_font_pt * 100.0).round() as u32).clamp(800, 3600);
    equalize_smartart_font_sizes(&mut placed, 750, max_font_100pt);

    let mut children: Vec<RawSceneNode> = Vec::with_capacity(placed.len());
    let mut next_id = gf_id.wrapping_mul(1000).wrapping_add(1);
    for sh in &placed {
        placed_shape_to_raw_nodes(
            sh,
            &spec,
            &rich_paragraphs,
            &fill_overrides,
            max_font_100pt,
            &mut next_id,
            &mut children,
        );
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

#[allow(clippy::too_many_arguments)]
fn build_smartart_box_shape(
    shape_id: u32,
    name: String,
    xfrm: Transform2D,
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
            x: xfrm.x,
            y: xfrm.y,
            cx: Emu(xfrm.cx.0.max(25_400)),
            cy: Emu(xfrm.cy.0.max(25_400)),
            rot: xfrm.rot,
            flip_h: xfrm.flip_h,
            flip_v: xfrm.flip_v,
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

#[cfg(test)]
mod tests {
    use super::*;
    use pptx5_model::ThemePalette;
    use pptx5_xml::parse_xml;

    #[test]
    fn native_smartart_engine_synthesizes_all_11_diagram_families_without_cached_drawing() {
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

        for (layout_uid, expected_family) in [
            (
                "urn:microsoft.com/office/officeart/2005/8/layout/orgChart1",
                SmartArtFamily::HierarchyOrgChart,
            ),
            (
                "urn:microsoft.com/office/officeart/2005/8/layout/cycle1",
                SmartArtFamily::CycleOrbit,
            ),
            (
                "urn:microsoft.com/office/officeart/2005/8/layout/radial1",
                SmartArtFamily::RadialHub,
            ),
            (
                "urn:microsoft.com/office/officeart/2005/8/layout/chevron1",
                SmartArtFamily::ChevronProcess,
            ),
            (
                "urn:microsoft.com/office/officeart/2005/8/layout/bendingProcess2",
                SmartArtFamily::BendingSnakeProcess,
            ),
            (
                "urn:microsoft.com/office/officeart/2005/8/layout/matrix1",
                SmartArtFamily::MatrixQuadrant,
            ),
            (
                "urn:microsoft.com/office/officeart/2005/8/layout/pyramid1",
                SmartArtFamily::PyramidStack,
            ),
            (
                "urn:microsoft.com/office/officeart/2005/8/layout/funnel1",
                SmartArtFamily::FunnelStack,
            ),
            (
                "urn:microsoft.com/office/officeart/2005/8/layout/venn1",
                SmartArtFamily::VennOverlap,
            ),
            (
                "urn:microsoft.com/office/officeart/2005/8/layout/timeline1",
                SmartArtFamily::TimelineSpine,
            ),
            (
                "urn:microsoft.com/office/officeart/2005/8/layout/vList1",
                SmartArtFamily::VerticalList,
            ),
        ] {
            let lo_xml = format!(
                "<dgm:layoutDef xmlns:dgm=\"http://schemas.openxmlformats.org/drawingml/2006/diagram\" uniqueId=\"{}\"><dgm:layoutNode><dgm:constrLst><dgm:constr type=\"primFontSz\" val=\"14\"/></dgm:constrLst></dgm:layoutNode></dgm:layoutDef>",
                layout_uid
            );
            let lo_doc = parse_xml(&lo_xml).expect("layoutDef xml");
            let graph = DiagramDataGraph::from_data_model_xml(&data_doc.root, &theme, &cmap)
                .expect("graph");
            let spec = SmartArtLayoutSpec::from_layout_def_and_graph(Some(&lo_doc.root), &graph);
            assert_eq!(
                spec.resolved_family, expected_family,
                "family mismatch on {}",
                layout_uid
            );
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
            assert!(
                grp.children.len() >= 4,
                "failed on {} (got {})",
                layout_uid,
                grp.children.len()
            );
        }
    }
}
