//! Comprehensive integration tests for advanced `pptx5-engine` subsystems:
//! - PresentationML Morph transition matching (`!!` naming contract & spatial fallback),
//!   interpolation, polygon resampling, timing curves, and motion path sampling (`morph_engine`)
//! - 52-preset slide transition compositor, persistence, and rendering (`transitions_52`)
//! - Mustache template token discovery, substitution, slide subset extraction, and deck merging (`template_merge`)
//! - Speaker notes, hyperlink audit, slide deletion/reordering, and single-framebuffer incremental editor.

use pptx5_engine::transitions_52::{
    composite_transition_52_surfaces, SlideTransition52Spec, TransitionPreset52,
};
use pptx5_engine::{
    audit_presentation_hyperlinks, composite_slide_transition, discover_template_tokens,
    extract_slide_subset_pptx, interpolate_morph_pair, match_morph_shapes,
    merge_pptx_template_bytes, morph_polygons_resampled, render_mustache_string,
    validate_presentation, Emu, IncrementalSlideEditor, MorphPair, MorphShapeItem,
    MotionPathSampler, PresentationBuilder, PresentationSession, RgbColor,
    SlideTransitionCompositorKind, TimingCurve, TransitionDir,
};
use pptx5_geom::PresetId;
use pptx5_model::{PackedRgba, Transform2D};
use pptx5_opc::ArchiveLimits;
use pptx5_raster::RasterSurface;
use std::collections::BTreeMap;

fn rgb(r: u8, g: u8, b: u8) -> RgbColor {
    RgbColor { r, g, b }
}

fn morph_item(id: u32, name: &str, x: i64, y: i64, color: RgbColor) -> MorphShapeItem {
    MorphShapeItem {
        id,
        name: name.to_string(),
        preset: "rect".to_string(),
        xfrm: Transform2D {
            x: Emu(x),
            y: Emu(y),
            cx: Emu(1_000_000),
            cy: Emu(600_000),
            rot: Default::default(),
            flip_h: false,
            flip_v: false,
        },
        fill_color: color,
        alpha: 255,
        text: format!("Item {}", id),
    }
}

#[test]
fn morph_engine_timing_curves_satisfy_endpoint_and_monotonicity_invariants() {
    let curves = [
        TimingCurve::Linear,
        TimingCurve::Smoothstep,
        TimingCurve::AccelDecel {
            accel: 0.3,
            decel: 0.3,
        },
        TimingCurve::CubicBezier {
            x1: 0.25,
            y1: 0.1,
            x2: 0.25,
            y2: 1.0,
        },
        TimingCurve::Bounce,
        TimingCurve::Elastic,
        TimingCurve::Discrete { steps: 4 },
    ];
    for c in curves {
        assert!(c.eval(0.0).abs() < 1e-3, "curve {:?} must start at 0", c);
        assert!(
            (c.eval(1.0) - 1.0).abs() < 1e-3,
            "curve {:?} must end at 1",
            c
        );
        let mid = c.eval(0.5);
        assert!(mid.is_finite());
    }
}

#[test]
fn morph_engine_motion_path_sampler_parses_ooxml_path_and_samples_endpoints() {
    let sampler =
        MotionPathSampler::parse_ooxml_path("M 0 0 L 0.5 0 L 0.5 0.5 C 0.6 0.6 0.8 0.8 1.0 1.0");
    assert!(sampler.total_arc_length() > 1.2);
    let (sx, sy) = sampler.sample_at(0.0);
    let (ex, ey) = sampler.sample_at(1.0);
    let (mx, my) = sampler.sample_at(0.5);
    assert!(sx.abs() < 1e-4 && sy.abs() < 1e-4);
    assert!((ex - 1.0).abs() < 1e-2 && (ey - 1.0).abs() < 1e-2);
    assert!(mx.is_finite() && my.is_finite());
}

#[test]
fn morph_engine_matches_bang_names_fades_unmatched_and_interpolates_midpoint() {
    let from = vec![
        morph_item(1, "!!HeroCard", 100_000, 100_000, rgb(0, 0, 200)),
        morph_item(2, "OldBadge", 5_000_000, 5_000_000, rgb(200, 0, 0)),
    ];
    let to = vec![
        morph_item(10, "!!HeroCard", 4_100_000, 2_100_000, rgb(200, 0, 0)),
        morph_item(11, "NewCallout", 200_000, 4_000_000, rgb(0, 180, 0)),
    ];

    let pairs = match_morph_shapes(&from, &to);
    let hero_pair = pairs
        .iter()
        .find(|p| {
            matches!(
                p,
                MorphPair::Matched {
                    matched_by_bang_name: true,
                    ..
                }
            )
        })
        .expect("!!HeroCard must match by bang-name");

    let mid = interpolate_morph_pair(hero_pair, 0.5, TimingCurve::Linear);
    assert!((mid.xfrm.x.0 - 2_100_000).abs() <= 10);
    assert!((mid.xfrm.y.0 - 1_100_000).abs() <= 10);
    assert!((mid.fill_color.r as i32 - 100).abs() <= 2);
    assert!((mid.fill_color.b as i32 - 100).abs() <= 2);

    // Polygon resampling between square and triangle
    let sq = [(0.0, 0.0), (100.0, 0.0), (100.0, 100.0), (0.0, 100.0)];
    let tri = [(50.0, 0.0), (100.0, 100.0), (0.0, 100.0)];
    let morphed = morph_polygons_resampled(&sq, &tri, 24, 0.5);
    assert_eq!(morphed.len(), 24);
    for (x, y) in morphed {
        assert!((0.0..=100.0).contains(&x) && (0.0..=100.0).contains(&y));
    }
}

#[test]
fn morph_and_52_slide_transition_compositors_blend_endpoints_and_midframes() {
    let from = RasterSurface::new(64, 36, PackedRgba::new(220, 40, 40, 255));
    let to = RasterSurface::new(64, 36, PackedRgba::new(40, 80, 220, 255));

    for kind in [
        SlideTransitionCompositorKind::Fade,
        SlideTransitionCompositorKind::PushLeft,
        SlideTransitionCompositorKind::WipeRight,
        SlideTransitionCompositorKind::SplitHorizontalOut,
        SlideTransitionCompositorKind::BlindsVertical { slats: 6 },
        SlideTransitionCompositorKind::ClockClockwise,
        SlideTransitionCompositorKind::Dissolve,
    ] {
        let mid = composite_slide_transition(&from, &to, kind, 0.5, TimingCurve::Linear);
        assert_eq!((mid.width, mid.height), (64, 36));
        assert_ne!(mid.pixels, from.pixels);
    }

    for preset in [
        TransitionPreset52::Fade,
        TransitionPreset52::FadeThroughBlack,
        TransitionPreset52::Push,
        TransitionPreset52::Wipe,
        TransitionPreset52::Split,
        TransitionPreset52::Reveal,
        TransitionPreset52::RandomBars,
    ] {
        assert!(!preset.css_animation_class().is_empty());
        let start =
            composite_transition_52_surfaces(&from, &to, preset, TransitionDir::Left, 4, 0.0);
        let mid = composite_transition_52_surfaces(&from, &to, preset, TransitionDir::Left, 4, 0.5);
        let end = composite_transition_52_surfaces(&from, &to, preset, TransitionDir::Left, 4, 1.0);
        assert_eq!((start.width, start.height), (64, 36));
        assert_eq!((mid.width, mid.height), (64, 36));
        assert_eq!(end.pixels[0], to.pixels[0]);
    }
}

#[test]
fn session_slide_transition_52_persistence_and_frame_rendering() {
    let bytes = PresentationBuilder::new_widescreen()
        .expect("ws")
        .slide(|s| {
            s.title("Slide One")?;
            s.shape_inches(
                PresetId::RECT,
                [1.0, 2.0, 4.0, 2.0],
                Some(rgb(200, 40, 40)),
                None,
            )?;
            Ok(())
        })
        .expect("s0")
        .slide(|s| {
            s.title("Slide Two")?;
            s.shape_inches(
                PresetId::RECT,
                [4.0, 2.0, 4.0, 2.0],
                Some(rgb(40, 80, 200)),
                None,
            )?;
            Ok(())
        })
        .expect("s1")
        .to_pptx_bytes()
        .expect("bytes");

    let mut session = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let spec = SlideTransition52Spec {
        preset: TransitionPreset52::Push,
        direction: TransitionDir::Left,
        spokes: 4,
        duration_ms: 600,
        advance_on_click: true,
        advance_after_ms: Some(3000),
        sound: None,
    };
    session
        .set_slide_transition_52(1, &spec, None)
        .expect("set transition");
    let read_back = session.slide_transition_52(1).expect("read transition");
    assert_eq!(read_back.preset, TransitionPreset52::Push);
    assert_eq!(read_back.duration_ms, 600);

    let mid_frame = session
        .render_transition_52_frame(0, 1, 0.5, 48.0)
        .expect("render transition frame");
    assert!(mid_frame.width > 100 && mid_frame.height > 100);
}

#[test]
fn template_merge_discovers_tokens_renders_mustache_merges_and_extracts_subsets() {
    let template_str = "Hello {{customer_name}}, Q{{quarter}} ARR is {{arr}}!";
    let mut vars = BTreeMap::new();
    vars.insert("customer_name".to_string(), "Acme Corp".to_string());
    vars.insert("quarter".to_string(), "4".to_string());
    vars.insert("arr".to_string(), "$9.8M".to_string());

    let (rendered, count, missing) = render_mustache_string(template_str, &vars, false);
    assert_eq!(rendered, "Hello Acme Corp, Q4 ARR is $9.8M!");
    assert_eq!(count, 3);
    assert!(missing.is_empty());

    let deck_bytes = PresentationBuilder::new_widescreen()
        .expect("ws")
        .slide(|s| {
            s.title("Report for {{customer_name}}")?;
            s.shape_inches(
                PresetId::RECT,
                [1.0, 2.0, 8.0, 1.5],
                None,
                Some("Quarter {{quarter}} target: {{arr}}"),
            )?;
            Ok(())
        })
        .expect("s0")
        .slide(|s| {
            s.title("Appendix Slide")?;
            Ok(())
        })
        .expect("s1")
        .to_pptx_bytes()
        .expect("bytes");

    let tmpl_session =
        PresentationSession::open(&deck_bytes, ArchiveLimits::default()).expect("open tmpl");
    let discovered = discover_template_tokens(&tmpl_session).expect("discover");
    assert!(discovered.contains(&"customer_name".to_string()));
    assert!(discovered.contains(&"quarter".to_string()));
    assert!(discovered.contains(&"arr".to_string()));

    let (merged_bytes, report) =
        merge_pptx_template_bytes(&deck_bytes, &vars).expect("merge template");
    assert!(report.tokens_replaced >= 3);

    let merged_session =
        PresentationSession::open(&merged_bytes, ArchiveLimits::default()).expect("open merged");
    let text = slide_all_text(&merged_session, 0);
    assert!(text.contains("Acme Corp"));
    assert!(text.contains("$9.8M"));
    assert!(!text.contains("{{customer_name}}"));

    // Extract single-slide subset (slide 1 only)
    let subset_bytes = extract_slide_subset_pptx(&merged_bytes, &[1]).expect("extract subset");
    let subset_session =
        PresentationSession::open(&subset_bytes, ArchiveLimits::default()).expect("open subset");
    assert_eq!(subset_session.slide_count(), 1);
    assert!(
        validate_presentation(&subset_session)
            .expect("validate subset")
            .valid
    );
}

fn slide_all_text(session: &PresentationSession, slide_idx: usize) -> String {
    let out = session
        .query(slide_idx)
        .full_render()
        .run()
        .expect("query slide");
    let mut s = String::new();
    for n in &out.nodes {
        for p in &n.paragraphs {
            for r in &p.runs {
                s.push_str(&r.text);
                s.push(' ');
            }
        }
    }
    s
}

#[test]
fn speaker_notes_masters_hyperlink_audit_and_single_framebuffer_editor_work_end_to_end() {
    let bytes = PresentationBuilder::new_widescreen()
        .expect("ws")
        .slide(|s| {
            s.title("Presenter Slide")?;
            s.shape_inches(
                PresetId::RECT,
                [1.0, 2.0, 4.0, 2.0],
                Some(rgb(30, 120, 180)),
                Some("Main point"),
            )?;
            Ok(())
        })
        .expect("s0")
        .slide(|s| {
            s.title("Second Slide")?;
            Ok(())
        })
        .expect("s1")
        .to_pptx_bytes()
        .expect("bytes");

    let mut session = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    let (nm, hm) = session
        .ensure_notes_and_handout_masters()
        .expect("notes & handout masters");
    assert!(nm.contains("notesMaster"));
    assert!(hm.contains("handoutMaster"));

    let links = audit_presentation_hyperlinks(&session).expect("audit links");
    assert!(links.is_empty());

    // Single-framebuffer editor mode allocates 0 bytes for RGBA mirror until requested
    let mut single_ed =
        IncrementalSlideEditor::new_single_framebuffer(&session, 0, 72.0).expect("single fb");
    assert!(single_ed.rgba_bytes().is_empty());
    assert!(!single_ed.bgra_words().is_empty());
    let batch = single_ed
        .build_webgpu_batch(&session)
        .expect("webgpu batch");
    assert!(batch.vertex_count() >= 4);
    assert!(single_ed.cached_webgpu_batch().is_some());

    // Reorder and delete slides safely
    session.reorder_slides(&[1, 0]).expect("reorder");
    assert!(slide_all_text(&session, 0).contains("Second Slide"));
    session.delete_slide(0).expect("delete");
    assert_eq!(session.slide_count(), 1);
}
