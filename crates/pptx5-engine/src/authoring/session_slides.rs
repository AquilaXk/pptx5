use super::*;
use crate::{
    append_slide_relationship, read_rels_map, Emu, EngineError, PartTransaction,
    PresentationSession, PresetId, RgbColor, UndoEntry,
};
use pptx5_opc::{rels_path_for, ArchiveLimits, OpcPackage};
use pptx5_xml::{
    canonicalize_ooxml_element, parse_xml, serialize_xml, XmlDocument, XmlElement, XmlNode,
};

impl PresentationSession {
    pub fn new_widescreen_16x9() -> Result<Self, EngineError> {
        Self::new_blank(Emu(12_192_000), Emu(6_858_000))
    }

    pub fn new_standard_4x3() -> Result<Self, EngineError> {
        Self::new_blank(Emu(9_144_000), Emu(6_858_000))
    }

    pub fn new_blank(width: Emu, height: Emu) -> Result<Self, EngineError> {
        let mut pkg = OpcPackage::new_empty();
        pkg.set_part(
            "[Content_Types].xml",
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Default Extension="png" ContentType="image/png"/>
  <Default Extension="jpeg" ContentType="image/jpeg"/>
  <Default Extension="jpg" ContentType="image/jpeg"/>
  <Default Extension="svg" ContentType="image/svg+xml"/>
  <Default Extension="xlsx" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"/>
  <Override PartName="/ppt/presentation.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml"/>
  <Override PartName="/ppt/slideMasters/slideMaster1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slideMaster+xml"/>
  <Override PartName="/ppt/slideLayouts/slideLayout1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slideLayout+xml"/>
  <Override PartName="/ppt/slides/slide1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slide+xml"/>
  <Override PartName="/ppt/theme/theme1.xml" ContentType="application/vnd.openxmlformats-officedocument.theme+xml"/>
  <Override PartName="/ppt/tableStyles.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.tableStyles+xml"/>
  <Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/>
  <Override PartName="/docProps/app.xml" ContentType="application/vnd.openxmlformats-officedocument.extended-properties+xml"/>
</Types>"#
                .to_vec(),
        );

        pkg.set_part(
            "_rels/.rels",
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="ppt/presentation.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/>
  <Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties" Target="docProps/app.xml"/>
</Relationships>"#
                .to_vec(),
        );

        pkg.set_part(
            "docProps/core.xml",
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
  <dc:title>Presentation</dc:title>
  <dc:creator>pptx5</dc:creator>
  <cp:lastModifiedBy>pptx5</cp:lastModifiedBy>
  <cp:revision>1</cp:revision>
</cp:coreProperties>"#
                .to_vec(),
        );

        pkg.set_part(
            "docProps/app.xml",
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties">
  <Application>pptx5</Application>
</Properties>"#
                .to_vec(),
        );

        let pres_xml = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:presentation xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:sldMasterIdLst><p:sldMasterId id="2147483648" r:id="rId1"/></p:sldMasterIdLst>
  <p:sldIdLst><p:sldId id="256" r:id="rId2"/></p:sldIdLst>
  <p:sldSz cx="{}" cy="{}"/>
  <p:notesSz cx="6858000" cy="9144000"/>
  <p:defaultTextStyle>
    <a:defPPr><a:defRPr lang="en-US" sz="1800"/></a:defPPr>
    <a:lvl1pPr algn="l"><a:defRPr sz="1800"/></a:lvl1pPr>
  </p:defaultTextStyle>
</p:presentation>"#,
            width.0.max(914_400),
            height.0.max(914_400)
        );
        pkg.set_part("ppt/presentation.xml", pres_xml.into_bytes());

        pkg.set_part(
            "ppt/_rels/presentation.xml.rels",
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster" Target="slideMasters/slideMaster1.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide" Target="slides/slide1.xml"/>
  <Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme" Target="theme/theme1.xml"/>
  <Relationship Id="rId4" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/tableStyles" Target="tableStyles.xml"/>
</Relationships>"#
                .to_vec(),
        );

        pkg.set_part(
            "ppt/theme/theme1.xml",
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" name="Office Theme">
  <a:themeElements>
    <a:clrScheme name="Office">
      <a:dk1><a:srgbClr val="000000"/></a:dk1>
      <a:lt1><a:srgbClr val="FFFFFF"/></a:lt1>
      <a:dk2><a:srgbClr val="44546A"/></a:dk2>
      <a:lt2><a:srgbClr val="E7E6E6"/></a:lt2>
      <a:accent1><a:srgbClr val="4472C4"/></a:accent1>
      <a:accent2><a:srgbClr val="ED7D31"/></a:accent2>
      <a:accent3><a:srgbClr val="A5A5A5"/></a:accent3>
      <a:accent4><a:srgbClr val="FFC000"/></a:accent4>
      <a:accent5><a:srgbClr val="5B9BD5"/></a:accent5>
      <a:accent6><a:srgbClr val="70AD47"/></a:accent6>
      <a:hlink><a:srgbClr val="0563C1"/></a:hlink>
      <a:folHlink><a:srgbClr val="954F72"/></a:folHlink>
    </a:clrScheme>
    <a:fontScheme name="Office">
      <a:majorFont><a:latin typeface="Calibri Light"/></a:majorFont>
      <a:minorFont><a:latin typeface="Calibri"/></a:minorFont>
    </a:fontScheme>
    <a:fmtScheme name="Office">
      <a:fillStyleLst>
        <a:solidFill><a:schemeClr val="phClr"/></a:solidFill>
        <a:solidFill><a:schemeClr val="phClr"><a:tint val="95000"/></a:schemeClr></a:solidFill>
        <a:solidFill><a:schemeClr val="phClr"><a:shade val="85000"/></a:schemeClr></a:solidFill>
      </a:fillStyleLst>
      <a:lnStyleLst>
        <a:ln w="9525"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln>
        <a:ln w="19050"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln>
        <a:ln w="25400"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln>
      </a:lnStyleLst>
      <a:effectStyleLst>
        <a:effectStyle><a:effectLst/></a:effectStyle>
      </a:effectStyleLst>
      <a:bgFillStyleLst>
        <a:solidFill><a:schemeClr val="phClr"/></a:solidFill>
        <a:solidFill><a:schemeClr val="phClr"><a:tint val="95000"/></a:schemeClr></a:solidFill>
        <a:solidFill><a:schemeClr val="phClr"><a:shade val="80000"/></a:schemeClr></a:solidFill>
      </a:bgFillStyleLst>
    </a:fmtScheme>
  </a:themeElements>
</a:theme>"#
                .to_vec(),
        );

        pkg.set_part(
            "ppt/tableStyles.xml",
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<a:tblStyleLst xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" def="{5C22544A-7EE6-4342-B048-85BDC9FD1C3A}"/>"#
                .to_vec(),
        );

        pkg.set_part(
            "ppt/slideMasters/slideMaster1.xml",
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sldMaster xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld>
    <p:bg><p:bgRef idx="1001"><a:schemeClr val="bg1"/></p:bgRef></p:bg>
    <p:spTree>
      <p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>
      <p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>
    </p:spTree>
  </p:cSld>
  <p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/>
  <p:sldLayoutIdLst><p:sldLayoutId id="2147483649" r:id="rId1"/></p:sldLayoutIdLst>
  <p:txStyles>
    <p:titleStyle><a:lvl1pPr algn="ctr"><a:defRPr sz="4400" b="1"/></a:lvl1pPr></p:titleStyle>
    <p:bodyStyle><a:lvl1pPr algn="l"><a:defRPr sz="2400"/></a:lvl1pPr></p:bodyStyle>
    <p:otherStyle><a:lvl1pPr algn="l"><a:defRPr sz="1800"/></a:lvl1pPr></p:otherStyle>
  </p:txStyles>
</p:sldMaster>"#
                .to_vec(),
        );

        pkg.set_part(
            "ppt/slideMasters/_rels/slideMaster1.xml.rels",
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout" Target="../slideLayouts/slideLayout1.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme" Target="../theme/theme1.xml"/>
</Relationships>"#
                .to_vec(),
        );

        pkg.set_part(
            "ppt/slideLayouts/slideLayout1.xml",
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sldLayout xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" type="blank" preserve="1">
  <p:cSld name="Blank">
    <p:spTree>
      <p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>
      <p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>
    </p:spTree>
  </p:cSld>
  <p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr>
</p:sldLayout>"#
                .to_vec(),
        );

        pkg.set_part(
            "ppt/slideLayouts/_rels/slideLayout1.xml.rels",
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster" Target="../slideMasters/slideMaster1.xml"/>
</Relationships>"#
                .to_vec(),
        );

        pkg.set_part(
            "ppt/slides/slide1.xml",
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld>
    <p:spTree>
      <p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>
      <p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>
    </p:spTree>
  </p:cSld>
  <p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr>
</p:sld>"#
                .to_vec(),
        );

        pkg.set_part(
            "ppt/slides/_rels/slide1.xml.rels",
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout" Target="../slideLayouts/slideLayout1.xml"/>
</Relationships>"#
                .to_vec(),
        );

        let bytes = pkg.to_bytes()?;
        Self::open(&bytes, ArchiveLimits::default())
    }

    pub fn define_slide_master(&mut self, spec: SlideMasterSpec) -> Result<usize, EngineError> {
        self.flush_dirty_slide_docs();
        let mut tx = PartTransaction::new();

        let mut layout_num = 1usize;
        while tx
            .read_current(
                &self.package,
                &format!("ppt/slideLayouts/slideLayout{}.xml", layout_num),
            )
            .is_some()
        {
            layout_num += 1;
        }
        let layout_path = format!("ppt/slideLayouts/slideLayout{}.xml", layout_num);

        let mut root = XmlElement::new("p:sldLayout");
        root.set_attr(
            "xmlns:a",
            "http://schemas.openxmlformats.org/drawingml/2006/main",
        );
        root.set_attr(
            "xmlns:r",
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
        );
        root.set_attr(
            "xmlns:p",
            "http://schemas.openxmlformats.org/presentationml/2006/main",
        );
        root.set_attr("type", "cust");
        root.set_attr("preserve", "1");

        let mut csld = XmlElement::new("p:cSld");
        csld.set_attr("name", spec.name.clone());
        if let Some(bg_c) = spec.background {
            let mut bg = XmlElement::new("p:bg");
            let mut bg_pr = XmlElement::new("p:bgPr");
            bg_pr
                .children
                .push(XmlNode::Element(build_solid_fill_xml(bg_c)));
            bg_pr
                .children
                .push(XmlNode::Element(XmlElement::new("a:effectLst")));
            bg.children.push(XmlNode::Element(bg_pr));
            csld.children.push(XmlNode::Element(bg));
        }

        let mut sp_tree = parse_xml(
            "<p:spTree><p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"0\" cy=\"0\"/><a:chOff x=\"0\" y=\"0\"/><a:chExt cx=\"0\" cy=\"0\"/></a:xfrm></p:grpSpPr></p:spTree>",
        )?
        .root;

        for (i, fs) in spec.fixed_shapes.iter().enumerate() {
            let sid = (i + 2) as u32;
            let mut sp = XmlElement::new("p:sp");
            let mut nv = XmlElement::new("p:nvSpPr");
            let mut cnv = XmlElement::new("p:cNvPr");
            cnv.set_attr("id", sid.to_string());
            cnv.set_attr("name", format!("MasterShape {}", sid));
            nv.children.push(XmlNode::Element(cnv));
            nv.children
                .push(XmlNode::Element(XmlElement::new("p:cNvSpPr")));
            nv.children
                .push(XmlNode::Element(XmlElement::new("p:nvPr")));
            sp.children.push(XmlNode::Element(nv));

            let mut sp_pr = XmlElement::new("p:spPr");
            sp_pr.children.push(XmlNode::Element(build_xfrm_xml(
                "a:xfrm", fs.x, fs.y, fs.cx, fs.cy, false, false,
            )));
            let mut prst = XmlElement::new("a:prstGeom");
            prst.set_attr("prst", fs.preset.as_str());
            prst.children
                .push(XmlNode::Element(XmlElement::new("a:avLst")));
            sp_pr.children.push(XmlNode::Element(prst));
            if let Some(fc) = fs.fill {
                sp_pr
                    .children
                    .push(XmlNode::Element(build_solid_fill_xml(fc)));
            } else {
                sp_pr
                    .children
                    .push(XmlNode::Element(XmlElement::new("a:noFill")));
            }
            sp.children.push(XmlNode::Element(sp_pr));
            if let Some(ref txt) = fs.text {
                sp.children.push(XmlNode::Element(build_simple_tx_body_xml(
                    txt,
                    fs.text_color,
                    fs.font_size_hundredths_pt,
                )));
            }
            sp_tree.children.push(XmlNode::Element(sp));
        }

        csld.children.push(XmlNode::Element(sp_tree));
        root.children.push(XmlNode::Element(csld));
        let mut ovr = XmlElement::new("p:clrMapOvr");
        ovr.children
            .push(XmlNode::Element(XmlElement::new("a:masterClrMapping")));
        root.children.push(XmlNode::Element(ovr));

        let layout_doc = XmlDocument {
            declaration: Some(
                "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>".to_string(),
            ),
            root,
        };
        tx.write_part(
            &self.package,
            &layout_path,
            serialize_xml(&layout_doc).into_bytes(),
        );
        tx.write_part(
            &self.package,
            &rels_path_for(&layout_path),
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster" Target="../slideMasters/slideMaster1.xml"/>
</Relationships>"#
                .to_vec(),
        );
        ensure_content_type_override(
            &self.package,
            &mut tx,
            &layout_path,
            "application/vnd.openxmlformats-officedocument.presentationml.slideLayout+xml",
        )?;

        if let Ok(m_str) = self
            .package
            .get_part_str("ppt/slideMasters/slideMaster1.xml")
        {
            let mut m_doc = parse_xml(m_str)?;
            let mut m_rels = read_rels_map(&self.package, "ppt/slideMasters/slideMaster1.xml");
            let rel_target = format!("../slideLayouts/slideLayout{}.xml", layout_num);
            let rid = append_slide_relationship(
                &self.package,
                &mut tx,
                "ppt/slideMasters/slideMaster1.xml",
                &mut m_rels,
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout",
                &rel_target,
                &layout_path,
            )?;
            let id_lst = m_doc.root.ensure_child_mut("p:sldLayoutIdLst");
            let mut lid = XmlElement::new("p:sldLayoutId");
            lid.set_attr("id", (2_147_483_648u64 + (layout_num as u64)).to_string());
            lid.set_attr("r:id", rid);
            id_lst.children.push(XmlNode::Element(lid));
            canonicalize_ooxml_element(&mut m_doc.root);
            tx.write_part(
                &self.package,
                "ppt/slideMasters/slideMaster1.xml",
                serialize_xml(&m_doc).into_bytes(),
            );
        }

        let committed = tx.finish(&mut self.package);
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        self.slide_cache.borrow_mut().clear();
        Ok(layout_num)
    }

    pub fn add_slide(&mut self, layout_number: usize) -> Result<usize, EngineError> {
        self.flush_dirty_slide_docs();
        let mut tx = PartTransaction::new();
        let eff_layout = if self
            .package
            .get_part(&format!(
                "ppt/slideLayouts/slideLayout{}.xml",
                layout_number
            ))
            .is_some()
        {
            layout_number
        } else {
            1
        };

        let mut slide_num = 1usize;
        while tx
            .read_current(&self.package, &format!("ppt/slides/slide{}.xml", slide_num))
            .is_some()
        {
            slide_num += 1;
        }
        let slide_path = format!("ppt/slides/slide{}.xml", slide_num);
        tx.write_part(
            &self.package,
            &slide_path,
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld>
    <p:spTree>
      <p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>
      <p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>
    </p:spTree>
  </p:cSld>
  <p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr>
</p:sld>"#
                .to_vec(),
        );
        let rels_xml = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout" Target="../slideLayouts/slideLayout{}.xml"/>
</Relationships>"#,
            eff_layout
        );
        tx.write_part(
            &self.package,
            &rels_path_for(&slide_path),
            rels_xml.into_bytes(),
        );
        ensure_content_type_override(
            &self.package,
            &mut tx,
            &slide_path,
            "application/vnd.openxmlformats-officedocument.presentationml.slide+xml",
        )?;

        let new_idx = self.register_slide_in_presentation_xml(&mut tx, &slide_path, slide_num)?;
        let committed = tx.finish(&mut self.package);
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        self.rebuild_slide_paths_from_presentation()?;
        Ok(new_idx)
    }

    pub fn duplicate_slide(&mut self, source_index: usize) -> Result<usize, EngineError> {
        self.flush_dirty_slide_docs();
        let src_path = self
            .slide_paths
            .get(source_index)
            .ok_or(EngineError::InvalidSlideIndex(source_index))?
            .clone();
        let src_bytes = self
            .package
            .get_part(&src_path)
            .ok_or_else(|| EngineError::Opc(pptx5_opc::OpcError::PartNotFound(src_path.clone())))?
            .to_vec();
        let src_rels_bytes = self
            .package
            .get_part(&rels_path_for(&src_path))
            .map(|b| b.to_vec());

        let mut tx = PartTransaction::new();
        let mut slide_num = 1usize;
        while tx
            .read_current(&self.package, &format!("ppt/slides/slide{}.xml", slide_num))
            .is_some()
        {
            slide_num += 1;
        }
        let dst_path = format!("ppt/slides/slide{}.xml", slide_num);
        tx.write_part(&self.package, &dst_path, src_bytes);
        if let Some(rb) = src_rels_bytes {
            tx.write_part(&self.package, &rels_path_for(&dst_path), rb);
        }
        ensure_content_type_override(
            &self.package,
            &mut tx,
            &dst_path,
            "application/vnd.openxmlformats-officedocument.presentationml.slide+xml",
        )?;
        let new_idx = self.register_slide_in_presentation_xml(&mut tx, &dst_path, slide_num)?;
        let committed = tx.finish(&mut self.package);
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        self.rebuild_slide_paths_from_presentation()?;
        Ok(new_idx)
    }

    pub fn delete_slide(&mut self, slide_index: usize) -> Result<(), EngineError> {
        if slide_index >= self.slide_paths.len() {
            return Err(EngineError::InvalidSlideIndex(slide_index));
        }
        if self.slide_paths.len() <= 1 {
            return Err(EngineError::MissingStructure(
                "cannot delete the only remaining slide",
            ));
        }
        self.flush_dirty_slide_docs();
        let target_path = self.slide_paths[slide_index].clone();
        let mut tx = PartTransaction::new();

        let pres_rels = read_rels_map(&self.package, "ppt/presentation.xml");
        let target_rid = pres_rels
            .iter()
            .find(|(_, (_, t))| *t == target_path)
            .map(|(rid, _)| rid.clone());

        let pres_str = self.package.get_part_str("ppt/presentation.xml")?;
        let mut pres_doc = parse_xml(pres_str)?;
        if let (Some(ref rid), Some(id_lst)) =
            (target_rid, pres_doc.root.find_child_mut("sldIdLst"))
        {
            id_lst.children.retain(|n| match n {
                XmlNode::Element(el) => {
                    el.attr("r:id").or_else(|| el.attr("id")) != Some(rid.as_str())
                }
                XmlNode::Text(_) => true,
            });
            tx.write_part(
                &self.package,
                "ppt/presentation.xml",
                serialize_xml(&pres_doc).into_bytes(),
            );
        }

        let committed = tx.finish(&mut self.package);
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        self.rebuild_slide_paths_from_presentation()
    }

    pub fn reorder_slides(&mut self, permutation: &[usize]) -> Result<(), EngineError> {
        let n = self.slide_paths.len();
        if permutation.len() != n {
            return Err(EngineError::MissingStructure(
                "reorder permutation length mismatch",
            ));
        }
        let mut seen = vec![false; n];
        for &idx in permutation {
            if idx >= n || seen[idx] {
                return Err(EngineError::InvalidSlideIndex(idx));
            }
            seen[idx] = true;
        }
        self.flush_dirty_slide_docs();
        let mut tx = PartTransaction::new();
        let pres_str = self.package.get_part_str("ppt/presentation.xml")?;
        let mut pres_doc = parse_xml(pres_str)?;
        if let Some(id_lst) = pres_doc.root.find_child_mut("sldIdLst") {
            let elems: Vec<XmlElement> = id_lst
                .child_elements()
                .filter(|e| e.local_name() == "sldId")
                .cloned()
                .collect();
            if elems.len() == n {
                id_lst.children.clear();
                for &idx in permutation {
                    id_lst.children.push(XmlNode::Element(elems[idx].clone()));
                }
                tx.write_part(
                    &self.package,
                    "ppt/presentation.xml",
                    serialize_xml(&pres_doc).into_bytes(),
                );
            }
        }
        let committed = tx.finish(&mut self.package);
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        self.rebuild_slide_paths_from_presentation()
    }

    fn register_slide_in_presentation_xml(
        &self,
        tx: &mut PartTransaction,
        slide_path: &str,
        slide_num: usize,
    ) -> Result<usize, EngineError> {
        let mut pres_rels = read_rels_map(&self.package, "ppt/presentation.xml");
        let rel_target = format!("slides/slide{}.xml", slide_num);
        let rid = append_slide_relationship(
            &self.package,
            tx,
            "ppt/presentation.xml",
            &mut pres_rels,
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide",
            &rel_target,
            slide_path,
        )?;

        let pres_raw = tx
            .read_current(&self.package, "ppt/presentation.xml")
            .ok_or(EngineError::MissingStructure(
                "missing ppt/presentation.xml",
            ))?
            .to_vec();
        let mut pres_doc = parse_xml(
            std::str::from_utf8(&pres_raw)
                .map_err(|_| EngineError::MissingStructure("non-utf8 presentation.xml"))?,
        )?;
        let id_lst = pres_doc.root.ensure_child_mut("p:sldIdLst");
        let max_id = id_lst
            .child_elements()
            .filter_map(|e| e.attr_u32("id"))
            .max()
            .unwrap_or(255);
        let mut sld_id = XmlElement::new("p:sldId");
        sld_id.set_attr("id", (max_id + 1).to_string());
        sld_id.set_attr("r:id", rid);
        id_lst.children.push(XmlNode::Element(sld_id));
        let count = id_lst
            .child_elements()
            .filter(|e| e.local_name() == "sldId")
            .count();
        canonicalize_ooxml_element(&mut pres_doc.root);
        tx.write_part(
            &self.package,
            "ppt/presentation.xml",
            serialize_xml(&pres_doc).into_bytes(),
        );
        Ok(count.saturating_sub(1))
    }

    pub(crate) fn rebuild_slide_paths_from_presentation(&mut self) -> Result<(), EngineError> {
        let pres_xml = self.package.get_part_str("ppt/presentation.xml")?;
        let pres_doc = parse_xml(pres_xml)?;
        let pres_rels = read_rels_map(&self.package, "ppt/presentation.xml");
        let mut paths = Vec::new();
        if let Some(id_lst) = pres_doc.root.find_child("sldIdLst") {
            for sld_id in id_lst.child_elements() {
                if sld_id.local_name() == "sldId" {
                    if let Some(rid) = sld_id.attr("r:id").or_else(|| sld_id.attr("id")) {
                        if let Some((_, target)) = pres_rels.get(rid) {
                            paths.push(target.clone());
                        }
                    }
                }
            }
        }
        self.slide_paths = paths;
        self.slide_cache.borrow_mut().clear();
        self.live_slide_docs.borrow_mut().clear();
        self.dirty_slide_xml.borrow_mut().clear();
        Ok(())
    }

    pub fn next_shape_id_on_slide(&self, slide_index: usize) -> Result<u32, EngineError> {
        self.ensure_live_slide_doc(slide_index)?;
        let docs = self.live_slide_docs.borrow();
        let doc = docs
            .get(&slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?;
        fn scan_max_id(el: &XmlElement) -> u32 {
            let mut m = 1u32;
            if el.local_name() == "cNvPr" {
                if let Some(id) = el.attr_u32("id") {
                    m = m.max(id);
                }
            }
            for c in el.child_elements() {
                m = m.max(scan_max_id(c));
            }
            m
        }
        Ok(scan_max_id(&doc.root) + 1)
    }

    pub(crate) fn insert_raw_shape_element(
        &mut self,
        slide_index: usize,
        shape_el: XmlElement,
    ) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        let mut tx = PartTransaction::new();
        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        let sp_tree = doc
            .root
            .find_child_mut("cSld")
            .and_then(|c| c.find_child_mut("spTree"))
            .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
        sp_tree.children.push(XmlNode::Element(shape_el));
        canonicalize_ooxml_element(sp_tree);
        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_preset_shape(
        &mut self,
        slide_index: usize,
        preset: PresetId,
        x: Emu,
        y: Emu,
        cx: Emu,
        cy: Emu,
        fill: Option<RgbColor>,
        text: Option<&str>,
    ) -> Result<u32, EngineError> {
        let shape_id = self.next_shape_id_on_slide(slide_index)?;
        let mut sp = XmlElement::new("p:sp");
        let mut nv = XmlElement::new("p:nvSpPr");
        let mut cnv = XmlElement::new("p:cNvPr");
        cnv.set_attr("id", shape_id.to_string());
        cnv.set_attr("name", format!("{} {}", preset.as_str(), shape_id));
        nv.children.push(XmlNode::Element(cnv));
        nv.children
            .push(XmlNode::Element(XmlElement::new("p:cNvSpPr")));
        nv.children
            .push(XmlNode::Element(XmlElement::new("p:nvPr")));
        sp.children.push(XmlNode::Element(nv));

        let mut sp_pr = XmlElement::new("p:spPr");
        sp_pr.children.push(XmlNode::Element(build_xfrm_xml(
            "a:xfrm", x, y, cx, cy, false, false,
        )));
        let mut prst = XmlElement::new("a:prstGeom");
        prst.set_attr("prst", preset.as_str());
        prst.children
            .push(XmlNode::Element(XmlElement::new("a:avLst")));
        sp_pr.children.push(XmlNode::Element(prst));
        match fill {
            Some(c) => sp_pr
                .children
                .push(XmlNode::Element(build_solid_fill_xml(c))),
            None => sp_pr
                .children
                .push(XmlNode::Element(XmlElement::new("a:noFill"))),
        }
        sp.children.push(XmlNode::Element(sp_pr));
        if let Some(txt) = text {
            sp.children
                .push(XmlNode::Element(build_simple_tx_body_xml(txt, None, 1800)));
        }
        canonicalize_ooxml_element(&mut sp);
        self.insert_raw_shape_element(slide_index, sp)?;
        Ok(shape_id)
    }

    pub fn delete_shape(&mut self, slide_index: usize, shape_id: u32) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        let mut tx = PartTransaction::new();
        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        let sp_tree = doc
            .root
            .find_child_mut("cSld")
            .and_then(|c| c.find_child_mut("spTree"))
            .ok_or(EngineError::MissingStructure("missing p:spTree"))?;

        fn remove_by_id(container: &mut XmlElement, wanted: u32) -> bool {
            let before = container.children.len();
            container.children.retain(|n| match n {
                XmlNode::Element(el) => {
                    let nv = el
                        .find_child("nvSpPr")
                        .or_else(|| el.find_child("nvCxnSpPr"))
                        .or_else(|| el.find_child("nvPicPr"))
                        .or_else(|| el.find_child("nvGraphicFramePr"))
                        .or_else(|| el.find_child("nvGrpSpPr"));
                    let id = nv
                        .and_then(|x| x.find_child("cNvPr"))
                        .and_then(|c| c.attr_u32("id"));
                    id != Some(wanted)
                }
                XmlNode::Text(_) => true,
            });
            if container.children.len() < before {
                return true;
            }
            for node in &mut container.children {
                if let XmlNode::Element(el) = node {
                    if el.local_name() == "grpSp" && remove_by_id(el, wanted) {
                        return true;
                    }
                }
            }
            false
        }

        if !remove_by_id(sp_tree, shape_id) {
            return Err(EngineError::ShapeNotFound(shape_id));
        }
        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }
}
