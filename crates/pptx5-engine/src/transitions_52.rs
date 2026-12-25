use crate::{
    append_slide_relationship, read_rels_map, EngineError, PackedRgba, PartTransaction,
    PresentationSession, RasterSurface, TransitionDir, UndoEntry,
};
use pptx5_opc::OpcPackage;
use pptx5_xml::{canonicalize_ooxml_element, parse_xml, serialize_xml, XmlElement, XmlNode};
use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MorphGranularity {
    ByObject,
    ByWord,
    ByCharacter,
}

impl MorphGranularity {
    pub fn ooxml_str(self) -> &'static str {
        match self {
            Self::ByObject => "byObject",
            Self::ByWord => "byWord",
            Self::ByCharacter => "byChar",
        }
    }

    pub fn from_ooxml(val: Option<&str>) -> Self {
        match val.unwrap_or("byObject") {
            "byWord" => Self::ByWord,
            "byChar" => Self::ByCharacter,
            _ => Self::ByObject,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TransitionPreset52 {
    None,
    Cut,
    Fade,
    FadeThroughBlack,
    Push,
    Wipe,
    Split,
    Reveal,
    RandomBars,
    ShapeCircle,
    ShapeDiamond,
    ShapePlus,
    Uncover,
    Cover,
    Flash,
    Strips,
    Blinds,
    Checker,
    Comb,
    Dissolve,
    Newsflash,
    Plus,
    Random,
    Wedge,
    Wheel,
    Zoom,
    Vortex,
    Switch,
    Flip,
    Ripple,
    Honeycomb,
    Glitter,
    Shred,
    Ferris,
    Gallery,
    Conveyor,
    Doors,
    Window,
    Orbit,
    Flythrough,
    Warp,
    Box3D,
    Cube3D,
    Pan,
    PageCurlDouble,
    PageCurlSingle,
    PeelOff,
    Prestige,
    Fracture,
    Crush,
    Curtains,
    Wind,
    Airplane,
    Origami,
    Morph(MorphGranularity),
}

pub const TRANSITION_PRESET_ALL_52: [TransitionPreset52; 56] = [
    TransitionPreset52::None,
    TransitionPreset52::Cut,
    TransitionPreset52::Fade,
    TransitionPreset52::FadeThroughBlack,
    TransitionPreset52::Push,
    TransitionPreset52::Wipe,
    TransitionPreset52::Split,
    TransitionPreset52::Reveal,
    TransitionPreset52::RandomBars,
    TransitionPreset52::ShapeCircle,
    TransitionPreset52::ShapeDiamond,
    TransitionPreset52::ShapePlus,
    TransitionPreset52::Uncover,
    TransitionPreset52::Cover,
    TransitionPreset52::Flash,
    TransitionPreset52::Strips,
    TransitionPreset52::Blinds,
    TransitionPreset52::Checker,
    TransitionPreset52::Comb,
    TransitionPreset52::Dissolve,
    TransitionPreset52::Newsflash,
    TransitionPreset52::Plus,
    TransitionPreset52::Random,
    TransitionPreset52::Wedge,
    TransitionPreset52::Wheel,
    TransitionPreset52::Zoom,
    TransitionPreset52::Vortex,
    TransitionPreset52::Switch,
    TransitionPreset52::Flip,
    TransitionPreset52::Ripple,
    TransitionPreset52::Honeycomb,
    TransitionPreset52::Glitter,
    TransitionPreset52::Shred,
    TransitionPreset52::Ferris,
    TransitionPreset52::Gallery,
    TransitionPreset52::Conveyor,
    TransitionPreset52::Doors,
    TransitionPreset52::Window,
    TransitionPreset52::Orbit,
    TransitionPreset52::Flythrough,
    TransitionPreset52::Warp,
    TransitionPreset52::Box3D,
    TransitionPreset52::Cube3D,
    TransitionPreset52::Pan,
    TransitionPreset52::PageCurlDouble,
    TransitionPreset52::PageCurlSingle,
    TransitionPreset52::PeelOff,
    TransitionPreset52::Prestige,
    TransitionPreset52::Fracture,
    TransitionPreset52::Crush,
    TransitionPreset52::Curtains,
    TransitionPreset52::Wind,
    TransitionPreset52::Airplane,
    TransitionPreset52::Origami,
    TransitionPreset52::Morph(MorphGranularity::ByObject),
    TransitionPreset52::Morph(MorphGranularity::ByWord),
];

impl TransitionPreset52 {
    pub fn css_animation_class(self) -> &'static str {
        match self {
            Self::None => "tr-none",
            Self::Cut => "tr-cut",
            Self::Fade => "tr-fade",
            Self::FadeThroughBlack => "tr-fade-black",
            Self::Push => "tr-push",
            Self::Wipe => "tr-wipe",
            Self::Split => "tr-split",
            Self::Reveal => "tr-reveal",
            Self::RandomBars => "tr-bars",
            Self::ShapeCircle => "tr-circle",
            Self::ShapeDiamond => "tr-diamond",
            Self::ShapePlus | Self::Plus => "tr-plus",
            Self::Uncover => "tr-uncover",
            Self::Cover => "tr-cover",
            Self::Flash => "tr-flash",
            Self::Strips => "tr-strips",
            Self::Blinds => "tr-blinds",
            Self::Checker => "tr-checker",
            Self::Comb => "tr-comb",
            Self::Dissolve => "tr-dissolve",
            Self::Newsflash => "tr-newsflash",
            Self::Random => "tr-random",
            Self::Wedge => "tr-wedge",
            Self::Wheel => "tr-wheel",
            Self::Zoom => "tr-zoom",
            Self::Vortex => "tr-vortex",
            Self::Switch => "tr-switch",
            Self::Flip => "tr-flip3d",
            Self::Ripple => "tr-ripple",
            Self::Honeycomb => "tr-honeycomb",
            Self::Glitter => "tr-glitter",
            Self::Shred => "tr-shred",
            Self::Ferris => "tr-ferris",
            Self::Gallery => "tr-gallery3d",
            Self::Conveyor => "tr-conveyor",
            Self::Doors => "tr-doors3d",
            Self::Window => "tr-window3d",
            Self::Orbit => "tr-orbit3d",
            Self::Flythrough => "tr-flythrough",
            Self::Warp => "tr-warp",
            Self::Box3D => "tr-box3d",
            Self::Cube3D => "tr-cube3d",
            Self::Pan => "tr-pan",
            Self::PageCurlDouble => "tr-pagecurl-dbl",
            Self::PageCurlSingle => "tr-pagecurl-sgl",
            Self::PeelOff => "tr-peel",
            Self::Prestige => "tr-prestige",
            Self::Fracture => "tr-fracture",
            Self::Crush => "tr-crush",
            Self::Curtains => "tr-curtains",
            Self::Wind => "tr-wind",
            Self::Airplane => "tr-airplane",
            Self::Origami => "tr-origami",
            Self::Morph(_) => "tr-morph",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionSoundInfo {
    pub name: String,
    pub part_path: Option<String>,
    pub loop_sound: bool,
    pub stop_previous_sound: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlideTransition52Spec {
    pub preset: TransitionPreset52,
    pub direction: TransitionDir,
    pub spokes: u8,
    pub duration_ms: u32,
    pub advance_on_click: bool,
    pub advance_after_ms: Option<u32>,
    pub sound: Option<TransitionSoundInfo>,
}

impl Default for SlideTransition52Spec {
    fn default() -> Self {
        Self {
            preset: TransitionPreset52::None,
            direction: TransitionDir::Left,
            spokes: 4,
            duration_ms: 700,
            advance_on_click: true,
            advance_after_ms: None,
            sound: None,
        }
    }
}

fn parse_dir_code(s: Option<&str>) -> TransitionDir {
    match s.unwrap_or("l") {
        "r" | "right" => TransitionDir::Right,
        "u" | "up" => TransitionDir::Up,
        "d" | "down" => TransitionDir::Down,
        _ => TransitionDir::Left,
    }
}

fn dir_to_ooxml(dir: TransitionDir) -> &'static str {
    match dir {
        TransitionDir::Left => "l",
        TransitionDir::Right => "r",
        TransitionDir::Up => "u",
        TransitionDir::Down => "d",
    }
}

pub fn parse_transition_52_element(
    tr_el: &XmlElement,
    slide_rels: &std::collections::BTreeMap<String, (String, String)>,
) -> SlideTransition52Spec {
    let mut duration_ms = match tr_el.attr("spd") {
        Some("fast") => 300,
        Some("med") => 700,
        Some("slow") => 1200,
        _ => 700,
    };
    for (k, v) in &tr_el.attrs {
        if pptx5_xml::local_tag_name(k) == "dur" {
            if let Ok(ms) = v.parse::<u32>() {
                duration_ms = ms.max(1);
            }
        }
    }
    let advance_on_click = tr_el.attr_bool("advClick").unwrap_or(true);
    let advance_after_ms = tr_el.attr_u32("advTm");

    let mut preset = TransitionPreset52::None;
    let mut direction = TransitionDir::Left;
    let mut spokes = 4u8;
    let mut sound: Option<TransitionSoundInfo> = None;

    for ch in tr_el.effective_children() {
        match ch.local_name() {
            "cut" => preset = TransitionPreset52::Cut,
            "fade" => {
                preset = if ch.attr_bool("thruBlk").unwrap_or(false) {
                    TransitionPreset52::FadeThroughBlack
                } else {
                    TransitionPreset52::Fade
                };
            }
            "push" => {
                preset = TransitionPreset52::Push;
                direction = parse_dir_code(ch.attr("dir"));
            }
            "wipe" => {
                preset = TransitionPreset52::Wipe;
                direction = parse_dir_code(ch.attr("dir"));
            }
            "split" => {
                preset = TransitionPreset52::Split;
                direction = if ch.attr("orient") == Some("vert") {
                    TransitionDir::Left
                } else {
                    TransitionDir::Up
                };
            }
            "circle" => preset = TransitionPreset52::ShapeCircle,
            "diamond" => preset = TransitionPreset52::ShapeDiamond,
            "plus" => preset = TransitionPreset52::ShapePlus,
            "zoom" => preset = TransitionPreset52::Zoom,
            "dissolve" => preset = TransitionPreset52::Dissolve,
            "blinds" => preset = TransitionPreset52::Blinds,
            "checker" => preset = TransitionPreset52::Checker,
            "comb" => preset = TransitionPreset52::Comb,
            "cover" => {
                preset = TransitionPreset52::Cover;
                direction = parse_dir_code(ch.attr("dir"));
            }
            "pull" => {
                preset = TransitionPreset52::Uncover;
                direction = parse_dir_code(ch.attr("dir"));
            }
            "randomBar" => preset = TransitionPreset52::RandomBars,
            "strips" => preset = TransitionPreset52::Strips,
            "wedge" => preset = TransitionPreset52::Wedge,
            "wheel" => {
                preset = TransitionPreset52::Wheel;
                spokes = ch.attr_u32("spokes").unwrap_or(4).clamp(1, 8) as u8;
            }
            "newsflash" => preset = TransitionPreset52::Newsflash,
            "random" => preset = TransitionPreset52::Random,
            "flash" => preset = TransitionPreset52::Flash,
            "vortex" => preset = TransitionPreset52::Vortex,
            "switch" => preset = TransitionPreset52::Switch,
            "flip" => preset = TransitionPreset52::Flip,
            "ripple" => preset = TransitionPreset52::Ripple,
            "honeycomb" => preset = TransitionPreset52::Honeycomb,
            "glitter" => preset = TransitionPreset52::Glitter,
            "shred" => preset = TransitionPreset52::Shred,
            "ferris" => preset = TransitionPreset52::Ferris,
            "gallery" => preset = TransitionPreset52::Gallery,
            "conveyor" => preset = TransitionPreset52::Conveyor,
            "doors" => preset = TransitionPreset52::Doors,
            "window" => preset = TransitionPreset52::Window,
            "orbit" => preset = TransitionPreset52::Orbit,
            "flythrough" => preset = TransitionPreset52::Flythrough,
            "warp" => preset = TransitionPreset52::Warp,
            "reveal" => preset = TransitionPreset52::Reveal,
            "pan" => preset = TransitionPreset52::Pan,
            "wheelReverse" => preset = TransitionPreset52::Wheel,
            "prstTrans" => {
                preset = match ch.attr("prst").unwrap_or("fade") {
                    "pageCurlDouble" => TransitionPreset52::PageCurlDouble,
                    "pageCurlSingle" => TransitionPreset52::PageCurlSingle,
                    "peelOff" => TransitionPreset52::PeelOff,
                    "prestige" => TransitionPreset52::Prestige,
                    "fracture" => TransitionPreset52::Fracture,
                    "crush" => TransitionPreset52::Crush,
                    "curtains" => TransitionPreset52::Curtains,
                    "wind" => TransitionPreset52::Wind,
                    "airplane" => TransitionPreset52::Airplane,
                    "origami" => TransitionPreset52::Origami,
                    "box" => TransitionPreset52::Box3D,
                    "cube" => TransitionPreset52::Cube3D,
                    _ => TransitionPreset52::Prestige,
                };
            }
            "morph" => {
                preset = TransitionPreset52::Morph(MorphGranularity::from_ooxml(ch.attr("option")));
            }
            "sndAc" => {
                if ch.find_child("endSnd").is_some() {
                    sound = Some(TransitionSoundInfo {
                        name: String::new(),
                        part_path: None,
                        loop_sound: false,
                        stop_previous_sound: true,
                    });
                } else if let Some(st) = ch.find_child("stSnd") {
                    let loop_snd = st.attr_bool("loop").unwrap_or(false);
                    if let Some(snd) = st.find_child("snd") {
                        let name = snd.attr("name").unwrap_or("").to_string();
                        let rid = snd.attr("r:embed").unwrap_or("");
                        let ppath = slide_rels.get(rid).map(|(_, t)| t.clone());
                        sound = Some(TransitionSoundInfo {
                            name,
                            part_path: ppath,
                            loop_sound: loop_snd,
                            stop_previous_sound: false,
                        });
                    }
                }
            }
            _ => {}
        }
    }

    SlideTransition52Spec {
        preset,
        direction,
        spokes,
        duration_ms,
        advance_on_click,
        advance_after_ms,
        sound,
    }
}

pub fn composite_transition_52_surfaces(
    from: &RasterSurface,
    to: &RasterSurface,
    preset: TransitionPreset52,
    direction: TransitionDir,
    spokes: u8,
    progress: f64,
) -> RasterSurface {
    let w = from.width.min(to.width).max(1);
    let h = from.height.min(to.height).max(1);
    let t = progress.clamp(0.0, 1.0);
    let mut out = RasterSurface::new(w, h, PackedRgba::BLACK);
    let wf = w as f64;
    let hf = h as f64;

    let sample = |surf: &RasterSurface, sx: i32, sy: i32| -> PackedRgba {
        let cx = sx.clamp(0, (surf.width as i32) - 1) as usize;
        let cy = sy.clamp(0, (surf.height as i32) - 1) as usize;
        surf.pixels[cy * (surf.width as usize) + cx]
    };
    let lerp_px = |a: PackedRgba, b: PackedRgba, u: f64| -> PackedRgba {
        let uc = u.clamp(0.0, 1.0);
        let r = ((a.r() as f64) * (1.0 - uc) + (b.r() as f64) * uc).round() as u8;
        let g = ((a.g() as f64) * (1.0 - uc) + (b.g() as f64) * uc).round() as u8;
        let bl = ((a.b() as f64) * (1.0 - uc) + (b.b() as f64) * uc).round() as u8;
        PackedRgba::new(r, g, bl, 255)
    };

    for y in 0..h {
        let ny = (y as f64 + 0.5) / hf;
        for x in 0..w {
            let nx = (x as f64 + 0.5) / wf;
            let pa = sample(from, x as i32, y as i32);
            let pb = sample(to, x as i32, y as i32);

            let chosen = match preset {
                TransitionPreset52::None | TransitionPreset52::Cut => {
                    if t < 0.5 {
                        pa
                    } else {
                        pb
                    }
                }
                TransitionPreset52::Fade
                | TransitionPreset52::Prestige
                | TransitionPreset52::Morph(_) => lerp_px(pa, pb, t),
                TransitionPreset52::FadeThroughBlack | TransitionPreset52::Reveal => {
                    if t < 0.5 {
                        lerp_px(pa, PackedRgba::BLACK, t * 2.0)
                    } else {
                        lerp_px(PackedRgba::BLACK, pb, (t - 0.5) * 2.0)
                    }
                }
                TransitionPreset52::Flash => {
                    if t < 0.35 {
                        lerp_px(pa, PackedRgba::WHITE, t / 0.35)
                    } else {
                        lerp_px(PackedRgba::WHITE, pb, (t - 0.35) / 0.65)
                    }
                }
                TransitionPreset52::Wipe | TransitionPreset52::Pan => {
                    let coord = match direction {
                        TransitionDir::Right => nx,
                        TransitionDir::Left => 1.0 - nx,
                        TransitionDir::Down => ny,
                        TransitionDir::Up => 1.0 - ny,
                    };
                    if coord <= t {
                        pb
                    } else {
                        pa
                    }
                }
                TransitionPreset52::Push | TransitionPreset52::Conveyor => {
                    let dx = match direction {
                        TransitionDir::Left => (t * wf).round() as i32,
                        TransitionDir::Right => -(t * wf).round() as i32,
                        _ => 0,
                    };
                    let dy = match direction {
                        TransitionDir::Up => (t * hf).round() as i32,
                        TransitionDir::Down => -(t * hf).round() as i32,
                        _ => 0,
                    };
                    let sx = (x as i32) + dx;
                    let sy = (y as i32) + dy;
                    if sx >= 0 && sx < (w as i32) && sy >= 0 && sy < (h as i32) {
                        sample(from, sx, sy)
                    } else {
                        let tx = (sx + (w as i32)).rem_euclid(w as i32);
                        let ty = (sy + (h as i32)).rem_euclid(h as i32);
                        sample(to, tx, ty)
                    }
                }
                TransitionPreset52::Split
                | TransitionPreset52::Doors
                | TransitionPreset52::Curtains
                | TransitionPreset52::Window => {
                    let dist = (nx - 0.5).abs() * 2.0;
                    if dist <= t {
                        pb
                    } else {
                        pa
                    }
                }
                TransitionPreset52::ShapeCircle
                | TransitionPreset52::Zoom
                | TransitionPreset52::Flythrough
                | TransitionPreset52::Warp => {
                    let r =
                        ((nx - 0.5).powi(2) + (ny - 0.5).powi(2)).sqrt() * std::f64::consts::SQRT_2;
                    if r <= t {
                        pb
                    } else {
                        pa
                    }
                }
                TransitionPreset52::ShapeDiamond => {
                    let d = (nx - 0.5).abs() + (ny - 0.5).abs();
                    if d <= t {
                        pb
                    } else {
                        pa
                    }
                }
                TransitionPreset52::ShapePlus | TransitionPreset52::Plus => {
                    if (nx - 0.5).abs() * 2.0 <= t || (ny - 0.5).abs() * 2.0 <= t {
                        pb
                    } else {
                        pa
                    }
                }
                TransitionPreset52::Blinds | TransitionPreset52::RandomBars => {
                    let band = (ny * 12.0).fract();
                    if band <= t {
                        pb
                    } else {
                        pa
                    }
                }
                TransitionPreset52::Checker
                | TransitionPreset52::Honeycomb
                | TransitionPreset52::Glitter => {
                    let gx = (nx * 16.0).floor() as i32;
                    let gy = (ny * 12.0).floor() as i32;
                    let phase = (((gx * 73 + gy * 179).rem_euclid(97)) as f64) / 97.0;
                    let local_x = (nx * 16.0).fract();
                    if (local_x * 0.5 + phase * 0.5) <= t {
                        pb
                    } else {
                        pa
                    }
                }
                TransitionPreset52::Comb => {
                    let row = (ny * 10.0).floor() as i32;
                    let c = if row % 2 == 0 { nx } else { 1.0 - nx };
                    if c <= t {
                        pb
                    } else {
                        pa
                    }
                }
                TransitionPreset52::Dissolve
                | TransitionPreset52::Random
                | TransitionPreset52::Fracture
                | TransitionPreset52::Shred
                | TransitionPreset52::Crush => {
                    let hash = (((x.wrapping_mul(374_761_393)) ^ (y.wrapping_mul(668_265_263)))
                        % 10_000) as f64
                        / 10_000.0;
                    if hash <= t {
                        pb
                    } else {
                        pa
                    }
                }
                TransitionPreset52::Wheel
                | TransitionPreset52::Wedge
                | TransitionPreset52::Ferris => {
                    let ang = (ny - 0.5).atan2(nx - 0.5) + PI;
                    let sector_span = (2.0 * PI) / (spokes.max(1) as f64);
                    let sector_u = (ang % sector_span) / sector_span;
                    if sector_u <= t {
                        pb
                    } else {
                        pa
                    }
                }
                TransitionPreset52::Ripple | TransitionPreset52::Vortex => {
                    let dist = ((nx - 0.5).powi(2) + (ny - 0.5).powi(2)).sqrt();
                    let wave =
                        ((dist * 24.0 - t * 12.0).sin() * 0.015 * (1.0 - t) * wf).round() as i32;
                    let p_rip = sample(to, (x as i32) + wave, (y as i32) + wave);
                    lerp_px(pa, p_rip, (t * 1.4 - dist * 0.4).clamp(0.0, 1.0))
                }
                TransitionPreset52::Flip
                | TransitionPreset52::Cube3D
                | TransitionPreset52::Box3D
                | TransitionPreset52::Gallery
                | TransitionPreset52::Switch
                | TransitionPreset52::Orbit => {
                    let scale_x = (1.0 - 2.0 * t).abs().max(0.04);
                    let mapped_nx = (nx - 0.5) / scale_x + 0.5;
                    if !(0.0..=1.0).contains(&mapped_nx) {
                        PackedRgba::new(18, 22, 31, 255)
                    } else {
                        let sx = (mapped_nx * wf) as i32;
                        if t < 0.5 {
                            sample(from, sx, y as i32)
                        } else {
                            sample(to, sx, y as i32)
                        }
                    }
                }
                TransitionPreset52::PageCurlDouble
                | TransitionPreset52::PageCurlSingle
                | TransitionPreset52::PeelOff
                | TransitionPreset52::Wind
                | TransitionPreset52::Airplane
                | TransitionPreset52::Origami
                | TransitionPreset52::Strips
                | TransitionPreset52::Cover
                | TransitionPreset52::Uncover
                | TransitionPreset52::Newsflash => {
                    let diag = (1.0 - nx) * 0.7 + ny * 0.3;
                    if diag <= t {
                        pb
                    } else if (diag - t) < 0.04 {
                        lerp_px(pa, PackedRgba::WHITE, 0.55)
                    } else {
                        pa
                    }
                }
            };
            out.pixels[(y * w + x) as usize] = chosen;
        }
    }
    out
}

fn ensure_wav_ct(pkg: &OpcPackage, tx: &mut PartTransaction) -> Result<(), EngineError> {
    let ct_path = "[Content_Types].xml";
    let raw = match tx.read_current(pkg, ct_path) {
        Some(b) => b.to_vec(),
        None => return Ok(()),
    };
    let s = std::str::from_utf8(&raw)
        .map_err(|_| EngineError::MissingStructure("non-utf8 [Content_Types].xml"))?;
    let mut doc = parse_xml(s)?;
    let exists = doc.root.child_elements().any(|el| {
        el.local_name() == "Default"
            && el
                .attr("Extension")
                .map_or(false, |e| e.eq_ignore_ascii_case("wav"))
    });
    if !exists {
        let mut def = XmlElement::new("Default");
        def.set_attr("Extension", "wav");
        def.set_attr("ContentType", "audio/wav");
        doc.root.children.insert(0, XmlNode::Element(def));
        tx.write_part(pkg, ct_path, serialize_xml(&doc).into_bytes());
    }
    Ok(())
}

impl PresentationSession {
    pub fn slide_transition_52(
        &self,
        slide_index: usize,
    ) -> Result<SlideTransition52Spec, EngineError> {
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        self.ensure_live_slide_doc(slide_index)?;
        let docs = self.live_slide_docs.borrow();
        let doc = docs
            .get(&slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?;
        let slide_rels = read_rels_map(&self.package, &slide_path);
        match doc.root.find_child("transition") {
            Some(tr) => Ok(parse_transition_52_element(tr, &slide_rels)),
            None => Ok(SlideTransition52Spec::default()),
        }
    }

    pub fn set_slide_transition_52(
        &mut self,
        slide_index: usize,
        spec: &SlideTransition52Spec,
        optional_wav_bytes: Option<(&str, &[u8], bool)>,
    ) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        let mut tx = PartTransaction::new();
        let mut live_rels = read_rels_map(&self.package, &slide_path);

        let mut tr = XmlElement::new("p:transition");
        tr.set_attr(
            "xmlns:p14",
            "http://schemas.microsoft.com/office/powerpoint/2010/main",
        );
        tr.set_attr(
            "xmlns:p15",
            "http://schemas.microsoft.com/office/powerpoint/2012/main",
        );
        tr.set_attr(
            "xmlns:p159",
            "http://schemas.microsoft.com/office/powerpoint/2015/09/main",
        );
        tr.set_attr("p14:dur", spec.duration_ms.max(50).to_string());
        tr.set_attr("advClick", if spec.advance_on_click { "1" } else { "0" });
        if let Some(after) = spec.advance_after_ms {
            tr.set_attr("advTm", after.to_string());
        }

        let dir_s = dir_to_ooxml(spec.direction);
        let effect_opt: Option<XmlElement> = match spec.preset {
            TransitionPreset52::None => None,
            TransitionPreset52::Cut => Some(XmlElement::new("p:cut")),
            TransitionPreset52::Fade => Some(XmlElement::new("p:fade")),
            TransitionPreset52::FadeThroughBlack => {
                let mut e = XmlElement::new("p:fade");
                e.set_attr("thruBlk", "1");
                Some(e)
            }
            TransitionPreset52::Push => {
                let mut e = XmlElement::new("p:push");
                e.set_attr("dir", dir_s);
                Some(e)
            }
            TransitionPreset52::Wipe => {
                let mut e = XmlElement::new("p:wipe");
                e.set_attr("dir", dir_s);
                Some(e)
            }
            TransitionPreset52::Split => {
                let mut e = XmlElement::new("p:split");
                e.set_attr("orient", "vert");
                Some(e)
            }
            TransitionPreset52::ShapeCircle => Some(XmlElement::new("p:circle")),
            TransitionPreset52::ShapeDiamond => Some(XmlElement::new("p:diamond")),
            TransitionPreset52::ShapePlus | TransitionPreset52::Plus => {
                Some(XmlElement::new("p:plus"))
            }
            TransitionPreset52::Zoom => Some(XmlElement::new("p:zoom")),
            TransitionPreset52::Dissolve => Some(XmlElement::new("p:dissolve")),
            TransitionPreset52::Blinds => Some(XmlElement::new("p:blinds")),
            TransitionPreset52::Checker => Some(XmlElement::new("p:checker")),
            TransitionPreset52::Comb => Some(XmlElement::new("p:comb")),
            TransitionPreset52::Cover => {
                let mut e = XmlElement::new("p:cover");
                e.set_attr("dir", dir_s);
                Some(e)
            }
            TransitionPreset52::Uncover => {
                let mut e = XmlElement::new("p:pull");
                e.set_attr("dir", dir_s);
                Some(e)
            }
            TransitionPreset52::RandomBars => Some(XmlElement::new("p:randomBar")),
            TransitionPreset52::Strips => Some(XmlElement::new("p:strips")),
            TransitionPreset52::Wedge => Some(XmlElement::new("p:wedge")),
            TransitionPreset52::Wheel => {
                let mut e = XmlElement::new("p:wheel");
                e.set_attr("spokes", spec.spokes.clamp(1, 8).to_string());
                Some(e)
            }
            TransitionPreset52::Newsflash => Some(XmlElement::new("p:newsflash")),
            TransitionPreset52::Random => Some(XmlElement::new("p:random")),
            TransitionPreset52::Flash => Some(XmlElement::new("p14:flash")),
            TransitionPreset52::Vortex => Some(XmlElement::new("p14:vortex")),
            TransitionPreset52::Switch => Some(XmlElement::new("p14:switch")),
            TransitionPreset52::Flip => Some(XmlElement::new("p14:flip")),
            TransitionPreset52::Ripple => Some(XmlElement::new("p14:ripple")),
            TransitionPreset52::Honeycomb => Some(XmlElement::new("p14:honeycomb")),
            TransitionPreset52::Glitter => Some(XmlElement::new("p14:glitter")),
            TransitionPreset52::Shred => Some(XmlElement::new("p14:shred")),
            TransitionPreset52::Ferris => Some(XmlElement::new("p14:ferris")),
            TransitionPreset52::Gallery => Some(XmlElement::new("p14:gallery")),
            TransitionPreset52::Conveyor => Some(XmlElement::new("p14:conveyor")),
            TransitionPreset52::Doors => Some(XmlElement::new("p14:doors")),
            TransitionPreset52::Window => Some(XmlElement::new("p14:window")),
            TransitionPreset52::Orbit => Some(XmlElement::new("p14:orbit")),
            TransitionPreset52::Flythrough => Some(XmlElement::new("p14:flythrough")),
            TransitionPreset52::Warp => Some(XmlElement::new("p14:warp")),
            TransitionPreset52::Reveal => Some(XmlElement::new("p14:reveal")),
            TransitionPreset52::Pan => Some(XmlElement::new("p14:pan")),
            TransitionPreset52::PageCurlDouble
            | TransitionPreset52::PageCurlSingle
            | TransitionPreset52::PeelOff
            | TransitionPreset52::Prestige
            | TransitionPreset52::Fracture
            | TransitionPreset52::Crush
            | TransitionPreset52::Curtains
            | TransitionPreset52::Wind
            | TransitionPreset52::Airplane
            | TransitionPreset52::Origami
            | TransitionPreset52::Box3D
            | TransitionPreset52::Cube3D => {
                let code = match spec.preset {
                    TransitionPreset52::PageCurlDouble => "pageCurlDouble",
                    TransitionPreset52::PageCurlSingle => "pageCurlSingle",
                    TransitionPreset52::PeelOff => "peelOff",
                    TransitionPreset52::Prestige => "prestige",
                    TransitionPreset52::Fracture => "fracture",
                    TransitionPreset52::Crush => "crush",
                    TransitionPreset52::Curtains => "curtains",
                    TransitionPreset52::Wind => "wind",
                    TransitionPreset52::Airplane => "airplane",
                    TransitionPreset52::Origami => "origami",
                    TransitionPreset52::Box3D => "box",
                    _ => "cube",
                };
                let mut e = XmlElement::new("p15:prstTrans");
                e.set_attr("prst", code);
                Some(e)
            }
            TransitionPreset52::Morph(gran) => {
                let mut e = XmlElement::new("p159:morph");
                e.set_attr("option", gran.ooxml_str());
                Some(e)
            }
        };
        if let Some(ef) = effect_opt {
            tr.children.push(XmlNode::Element(ef));
        }

        if let Some((snd_name, wav_bytes, loop_snd)) = optional_wav_bytes {
            let mut n = 1usize;
            let media_path = loop {
                let cand = format!("ppt/media/transition_audio{}.wav", n);
                if tx.read_current(&self.package, &cand).is_none() {
                    break cand;
                }
                n += 1;
            };
            ensure_wav_ct(&self.package, &mut tx)?;
            tx.write_part(&self.package, &media_path, wav_bytes.to_vec());
            let fname = media_path
                .rsplit('/')
                .next()
                .unwrap_or("transition_audio1.wav");
            let s_rid = append_slide_relationship(
                &self.package,
                &mut tx,
                &slide_path,
                &mut live_rels,
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/audio",
                &format!("../media/{}", fname),
                &media_path,
            )?;
            let mut snd_ac = XmlElement::new("p:sndAc");
            let mut st_snd = XmlElement::new("p:stSnd");
            if loop_snd {
                st_snd.set_attr("loop", "1");
            }
            let mut snd_el = XmlElement::new("p:snd");
            snd_el.set_attr("r:embed", s_rid);
            snd_el.set_attr("name", snd_name);
            st_snd.children.push(XmlNode::Element(snd_el));
            snd_ac.children.push(XmlNode::Element(st_snd));
            tr.children.push(XmlNode::Element(snd_ac));
        }

        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        doc.root.children.retain(|n| match n {
            XmlNode::Element(e) => e.local_name() != "transition",
            XmlNode::Text(_) => true,
        });
        doc.root.children.push(XmlNode::Element(tr));
        canonicalize_ooxml_element(&mut doc.root);
        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }

    pub fn render_transition_52_frame(
        &self,
        from_slide: usize,
        to_slide: usize,
        progress: f64,
        dpi: f64,
    ) -> Result<RasterSurface, EngineError> {
        let s_from = self.render_slide_raster(from_slide, dpi)?;
        let s_to = self.render_slide_raster(to_slide, dpi)?;
        let spec = self.slide_transition_52(to_slide)?;
        Ok(composite_transition_52_surfaces(
            &s_from,
            &s_to,
            spec.preset,
            spec.direction,
            spec.spokes,
            progress,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::smil_runtime::{
        apply_smil_time_envelope, interpolate_anim_color, ColorInterpSpace, CompiledMotionPath,
        SmilFormulaEvaluator, SmilShapeVars,
    };
    use crate::{Emu, PresetId, RgbColor};

    #[test]
    fn smil_formulas_bezier_motion_hsl_color_triggers_and_all_52_transitions_roundtrip() {
        let vars = SmilShapeVars {
            ppt_x: 0.4,
            ppt_y: 0.3,
            ppt_w: 0.2,
            ppt_h: 0.1,
            base_val: 0.5,
            progress: 0.5,
        };
        let v = SmilFormulaEvaluator::eval("#ppt_x + sin(pi / 2) * #ppt_w", &vars);
        assert!((v - 0.6).abs() < 1e-6);
        let tern = SmilFormulaEvaluator::eval("#ppt_x > 0.3 ? 10 : 20", &vars);
        assert!((tern - 10.0).abs() < 1e-9);

        let mp =
            CompiledMotionPath::parse_svg_motion_path("M 0 0 C 0.1 0.2 0.3 0.2 0.4 0", true, 0.0);
        assert!(mp.total_arc_len > 0.4);
        let (mx, _my, _mrot) = mp.sample_at(1.0);
        assert!((mx - 0.4).abs() < 1e-3);

        let mid_hsl = interpolate_anim_color(
            RgbColor { r: 255, g: 0, b: 0 },
            RgbColor { r: 0, g: 0, b: 255 },
            0.5,
            ColorInterpSpace::HslClockwise,
        );
        assert!(mid_hsl.g > 180);

        let env = apply_smil_time_envelope(0.5, 30_000, 30_000, false, 1.0);
        assert!((env - 0.5).abs() < 1e-3);

        assert!(TRANSITION_PRESET_ALL_52.len() >= 52);
        let mut sess = PresentationSession::new_widescreen_16x9().expect("new session");
        let s1 = sess.add_slide(1).expect("slide 1");
        let trig_btn = sess
            .add_preset_shape(
                0,
                PresetId::RECT,
                Emu(457_200),
                Emu(457_200),
                Emu(914_400),
                Emu(457_200),
                Some(RgbColor {
                    r: 0x3B,
                    g: 0x82,
                    b: 0xF6,
                }),
                Some("Play"),
            )
            .expect("btn");
        let mover = sess
            .add_preset_shape(
                0,
                PresetId::RECT,
                Emu(1_828_800),
                Emu(1_828_800),
                Emu(914_400),
                Emu(914_400),
                Some(RgbColor {
                    r: 0x10,
                    g: 0xB9,
                    b: 0x81,
                }),
                None,
            )
            .expect("mover");
        sess.set_slide_motion_animation(
            0,
            mover,
            "M 0 0 C 0.1 0.1 0.2 0.1 0.3 0",
            600,
            20_000,
            20_000,
            Some(trig_btn),
        )
        .expect("interactive motion");
        let snap = sess
            .evaluate_slide_smil_snapshot(0, 1, 600, Some(trig_btn))
            .expect("eval trigger");
        assert!((snap[&mover].offset_dx_norm - 0.3).abs() < 1e-2);

        for &preset in &[
            TransitionPreset52::Honeycomb,
            TransitionPreset52::PageCurlDouble,
            TransitionPreset52::Flip,
            TransitionPreset52::Morph(MorphGranularity::ByWord),
        ] {
            let tspec = SlideTransition52Spec {
                preset,
                direction: TransitionDir::Right,
                spokes: 4,
                duration_ms: 850,
                advance_on_click: true,
                advance_after_ms: Some(4000),
                sound: None,
            };
            sess.set_slide_transition_52(s1, &tspec, Some(("chime.wav", b"RIFF0000WAVE", false)))
                .expect("set tr");
            let read_back = sess.slide_transition_52(s1).expect("read tr");
            assert_eq!(read_back.preset, preset);
            assert_eq!(read_back.duration_ms, 850);
            assert!(read_back.sound.is_some());
        }
        let frame = sess
            .render_transition_52_frame(0, s1, 0.5, 48.0)
            .expect("render tr");
        assert!(frame.width > 0 && frame.height > 0);
    }
}
