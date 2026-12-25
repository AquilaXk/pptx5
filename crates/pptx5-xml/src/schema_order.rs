//! Canonical ECMA-376 (`_tag_seq`) child element ordering for PresentationML, DrawingML, and ChartML.

use crate::{XmlElement, XmlNode};

fn child_rank_in_parent(parent_local: &str, child_local: &str) -> u16 {
    if child_local == "extLst" {
        return 2000;
    }
    let seq: &[&str] = match parent_local {
        "presentation" => &[
            "sldMasterIdLst",
            "notesMasterIdLst",
            "handoutMasterIdLst",
            "sldIdLst",
            "sldSz",
            "notesSz",
            "smartTags",
            "embeddedFontLst",
            "custShowLst",
            "photoAlbum",
            "custDataLst",
            "kinsoku",
            "defaultTextStyle",
            "modifyVerifier",
        ],
        "sld" => &["cSld", "clrMapOvr", "transition", "timing", "hf"],
        "sldLayout" => &["cSld", "clrMapOvr", "transition", "timing", "hf"],
        "sldMaster" => &[
            "cSld",
            "clrMap",
            "sldLayoutIdLst",
            "transition",
            "timing",
            "hf",
            "txStyles",
        ],
        "notes" => &["cSld", "clrMapOvr"],
        "cSld" => &["bg", "spTree", "custDataLst", "controls"],
        "spTree" | "grpSp" => &[
            "nvGrpSpPr",
            "grpSpPr",
            "sp",
            "grpSp",
            "graphicFrame",
            "cxnSp",
            "pic",
            "contentPart",
        ],
        "sp" => &["nvSpPr", "spPr", "style", "txBody"],
        "cxnSp" => &["nvCxnSpPr", "spPr", "style"],
        "pic" => &["nvPicPr", "blipFill", "spPr", "style"],
        "graphicFrame" => &["nvGraphicFramePr", "xfrm", "graphic"],
        "nvSpPr" => &["cNvPr", "cNvSpPr", "nvPr"],
        "nvCxnSpPr" => &["cNvPr", "cNvCxnSpPr", "nvPr"],
        "nvPicPr" => &["cNvPr", "cNvPicPr", "nvPr"],
        "nvGraphicFramePr" => &["cNvPr", "cNvGraphicFramePr", "nvPr"],
        "cNvPr" => &["hlinkClick", "hlinkHover"],
        "cNvCxnSpPr" => &["cxnSpLocks", "stCxn", "endCxn"],
        "nvPr" => &[
            "ph",
            "audioCd",
            "wavAudioFile",
            "audioFile",
            "videoFile",
            "quickTimeFile",
            "custDataLst",
        ],
        "spPr" => &[
            "xfrm",
            "custGeom",
            "prstGeom",
            "noFill",
            "solidFill",
            "gradFill",
            "blipFill",
            "pattFill",
            "grpFill",
            "ln",
            "effectLst",
            "effectDag",
            "scene3d",
            "sp3d",
            "bwMode",
        ],
        "ln" => &[
            "noFill",
            "solidFill",
            "gradFill",
            "pattFill",
            "prstDash",
            "custDash",
            "round",
            "bevel",
            "miter",
            "headEnd",
            "tailEnd",
        ],
        "blipFill" => &["blip", "srcRect", "tile", "stretch"],
        "txBody" | "rich" => &["bodyPr", "lstStyle", "p"],
        "bodyPr" => &[
            "prstTxWarp",
            "noAutofit",
            "normAutofit",
            "spAutoFit",
            "scene3d",
            "sp3d",
            "flatTx",
        ],
        "pPr" | "defPPr" | "lvl1pPr" | "lvl2pPr" | "lvl3pPr" | "lvl4pPr" | "lvl5pPr"
        | "lvl6pPr" | "lvl7pPr" | "lvl8pPr" | "lvl9pPr" => &[
            "lnSpc",
            "spcBef",
            "spcAft",
            "buClrTx",
            "buClr",
            "buSzTx",
            "buSzPct",
            "buSzPts",
            "buFontTx",
            "buFont",
            "buNone",
            "buAutoNum",
            "buChar",
            "buBlip",
            "tabLst",
            "defRPr",
        ],
        "rPr" | "defRPr" | "endParaRPr" => &[
            "ln",
            "noFill",
            "solidFill",
            "gradFill",
            "blipFill",
            "pattFill",
            "grpFill",
            "effectLst",
            "effectDag",
            "highlight",
            "uLnTx",
            "uLn",
            "uFillTx",
            "uFill",
            "latin",
            "ea",
            "cs",
            "sym",
            "hlinkClick",
            "hlinkMouseOver",
            "rtl",
        ],
        "chartSpace" => &[
            "date1904",
            "lang",
            "roundedCorners",
            "style",
            "clrMapOvr",
            "pivotSource",
            "protection",
            "chart",
            "spPr",
            "txPr",
            "externalData",
            "printSettings",
            "userShapes",
        ],
        "chart" => &[
            "title",
            "autoTitleDeleted",
            "pivotFmts",
            "view3D",
            "floor",
            "sideWall",
            "backWall",
            "plotArea",
            "legend",
            "plotVisOnly",
            "dispBlanksAs",
            "showDLblsOverMax",
        ],
        _ => return 500,
    };

    for (idx, &tag) in seq.iter().enumerate() {
        if tag == child_local {
            return idx as u16;
        }
    }
    1000
}

pub fn canonicalize_ooxml_element(el: &mut XmlElement) {
    let parent_local = el.local_name().to_string();
    let has_only_elements_or_trivia = el.children.iter().all(|n| match n {
        XmlNode::Element(_) | XmlNode::Comment(_) | XmlNode::ProcessingInstruction { .. } => true,
        XmlNode::Text(t) => t.trim().is_empty(),
        XmlNode::CData(_) => false,
    });

    if has_only_elements_or_trivia
        && parent_local != "spTree"
        && parent_local != "grpSp"
        && parent_local != "p"
    {
        // Attach each trivia node to the rank of its immediately following element so comments
        // and PIs remain associated with their target element during OOXML canonicalization.
        let n = el.children.len();
        let mut ranks = vec![1000u16; n];
        let mut next_el_rank = 1000u16;
        for i in (0..n).rev() {
            match &el.children[i] {
                XmlNode::Element(c) => {
                    next_el_rank = child_rank_in_parent(&parent_local, c.local_name());
                    ranks[i] = next_el_rank;
                }
                XmlNode::Text(_)
                | XmlNode::CData(_)
                | XmlNode::Comment(_)
                | XmlNode::ProcessingInstruction { .. } => {
                    ranks[i] = next_el_rank;
                }
            }
        }
        let mut indexed: Vec<(u16, usize, XmlNode)> = el
            .children
            .drain(..)
            .enumerate()
            .map(|(i, node)| (ranks[i], i, node))
            .collect();
        indexed.sort_by_key(|(rank, orig_idx, _)| (*rank, *orig_idx));
        el.children = indexed.into_iter().map(|(_, _, node)| node).collect();
    } else if parent_local == "spTree" || parent_local == "grpSp" {
        let n = el.children.len();
        let mut ranks = vec![10u16; n];
        let mut next_el_rank = 10u16;
        for i in (0..n).rev() {
            match &el.children[i] {
                XmlNode::Element(c) => {
                    next_el_rank = match c.local_name() {
                        "nvGrpSpPr" => 0u16,
                        "grpSpPr" => 1u16,
                        "extLst" => 2000u16,
                        _ => 10u16,
                    };
                    ranks[i] = next_el_rank;
                }
                XmlNode::Text(_)
                | XmlNode::CData(_)
                | XmlNode::Comment(_)
                | XmlNode::ProcessingInstruction { .. } => {
                    ranks[i] = next_el_rank;
                }
            }
        }
        let mut indexed: Vec<(u16, usize, XmlNode)> = el
            .children
            .drain(..)
            .enumerate()
            .map(|(i, node)| (ranks[i], i, node))
            .collect();
        indexed.sort_by_key(|(rank, orig_idx, _)| (*rank, *orig_idx));
        el.children = indexed.into_iter().map(|(_, _, node)| node).collect();
    }

    for node in &mut el.children {
        if let XmlNode::Element(child) = node {
            canonicalize_ooxml_element(child);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{parse_xml, serialize_xml};

    #[test]
    fn canonicalize_orders_sppr_and_presentation_children_per_ecma376() {
        let mut doc = parse_xml(
            "<p:spPr><a:ln w=\"12700\"/><a:solidFill><a:srgbClr val=\"FF0000\"/></a:solidFill><a:prstGeom prst=\"rect\"/><a:xfrm/></p:spPr>",
        )
        .unwrap();
        canonicalize_ooxml_element(&mut doc.root);
        let out = serialize_xml(&doc);
        let i_xfrm = out.find("a:xfrm").unwrap();
        let i_geom = out.find("a:prstGeom").unwrap();
        let i_fill = out.find("a:solidFill").unwrap();
        let i_ln = out.find("a:ln").unwrap();
        assert!(i_xfrm < i_geom && i_geom < i_fill && i_fill < i_ln);
    }
}
