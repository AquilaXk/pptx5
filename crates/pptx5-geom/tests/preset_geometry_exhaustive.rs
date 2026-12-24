use pptx5_geom::{
    compile_custom_geometry, compile_preset_into_arena, compute_geom_cse_key, GuideTable,
    PathArena, PresetId, SubpathFlags, SubpathShade, PRESET_COUNT, PRESET_NAMES,
};
use pptx5_xml::parse_xml;

#[test]
fn preset_000_accent_border_callout1_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("accentBorderCallout1").expect("valid preset");
    assert_eq!(pid.0 as usize, 0);
    assert_eq!(pid.as_str(), PRESET_NAMES[0]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_001_accent_border_callout2_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("accentBorderCallout2").expect("valid preset");
    assert_eq!(pid.0 as usize, 1);
    assert_eq!(pid.as_str(), PRESET_NAMES[1]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_002_accent_border_callout3_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("accentBorderCallout3").expect("valid preset");
    assert_eq!(pid.0 as usize, 2);
    assert_eq!(pid.as_str(), PRESET_NAMES[2]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_003_accent_callout1_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("accentCallout1").expect("valid preset");
    assert_eq!(pid.0 as usize, 3);
    assert_eq!(pid.as_str(), PRESET_NAMES[3]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_004_accent_callout2_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("accentCallout2").expect("valid preset");
    assert_eq!(pid.0 as usize, 4);
    assert_eq!(pid.as_str(), PRESET_NAMES[4]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_005_accent_callout3_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("accentCallout3").expect("valid preset");
    assert_eq!(pid.0 as usize, 5);
    assert_eq!(pid.as_str(), PRESET_NAMES[5]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2286000, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2286000, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2286000 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_006_action_button_back_previous_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("actionButtonBackPrevious").expect("valid preset");
    assert_eq!(pid.0 as usize, 6);
    assert_eq!(pid.as_str(), PRESET_NAMES[6]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2377440, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2377440, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2377440 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_007_action_button_beginning_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("actionButtonBeginning").expect("valid preset");
    assert_eq!(pid.0 as usize, 7);
    assert_eq!(pid.as_str(), PRESET_NAMES[7]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_008_action_button_blank_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("actionButtonBlank").expect("valid preset");
    assert_eq!(pid.0 as usize, 8);
    assert_eq!(pid.as_str(), PRESET_NAMES[8]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_009_action_button_document_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("actionButtonDocument").expect("valid preset");
    assert_eq!(pid.0 as usize, 9);
    assert_eq!(pid.as_str(), PRESET_NAMES[9]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_010_action_button_end_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("actionButtonEnd").expect("valid preset");
    assert_eq!(pid.0 as usize, 10);
    assert_eq!(pid.as_str(), PRESET_NAMES[10]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_011_action_button_forward_next_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("actionButtonForwardNext").expect("valid preset");
    assert_eq!(pid.0 as usize, 11);
    assert_eq!(pid.as_str(), PRESET_NAMES[11]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_012_action_button_help_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("actionButtonHelp").expect("valid preset");
    assert_eq!(pid.0 as usize, 12);
    assert_eq!(pid.as_str(), PRESET_NAMES[12]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2286000, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2286000, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 2286000 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_013_action_button_home_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("actionButtonHome").expect("valid preset");
    assert_eq!(pid.0 as usize, 13);
    assert_eq!(pid.as_str(), PRESET_NAMES[13]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2377440, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2377440, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 2377440 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_014_action_button_information_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("actionButtonInformation").expect("valid preset");
    assert_eq!(pid.0 as usize, 14);
    assert_eq!(pid.as_str(), PRESET_NAMES[14]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_015_action_button_movie_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("actionButtonMovie").expect("valid preset");
    assert_eq!(pid.0 as usize, 15);
    assert_eq!(pid.as_str(), PRESET_NAMES[15]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_016_action_button_return_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("actionButtonReturn").expect("valid preset");
    assert_eq!(pid.0 as usize, 16);
    assert_eq!(pid.as_str(), PRESET_NAMES[16]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_017_action_button_sound_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("actionButtonSound").expect("valid preset");
    assert_eq!(pid.0 as usize, 17);
    assert_eq!(pid.as_str(), PRESET_NAMES[17]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_018_arc_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("arc").expect("valid preset");
    assert_eq!(pid.0 as usize, 18);
    assert_eq!(pid.as_str(), PRESET_NAMES[18]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_019_bent_arrow_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("bentArrow").expect("valid preset");
    assert_eq!(pid.0 as usize, 19);
    assert_eq!(pid.as_str(), PRESET_NAMES[19]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2286000, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2286000, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2286000 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_020_bent_connector2_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("bentConnector2").expect("valid preset");
    assert_eq!(pid.0 as usize, 20);
    assert_eq!(pid.as_str(), PRESET_NAMES[20]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2377440, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2377440, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2377440 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_021_bent_connector3_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("bentConnector3").expect("valid preset");
    assert_eq!(pid.0 as usize, 21);
    assert_eq!(pid.as_str(), PRESET_NAMES[21]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_022_bent_connector4_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("bentConnector4").expect("valid preset");
    assert_eq!(pid.0 as usize, 22);
    assert_eq!(pid.as_str(), PRESET_NAMES[22]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_023_bent_connector5_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("bentConnector5").expect("valid preset");
    assert_eq!(pid.0 as usize, 23);
    assert_eq!(pid.as_str(), PRESET_NAMES[23]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_024_bent_up_arrow_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("bentUpArrow").expect("valid preset");
    assert_eq!(pid.0 as usize, 24);
    assert_eq!(pid.as_str(), PRESET_NAMES[24]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_025_bevel_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("bevel").expect("valid preset");
    assert_eq!(pid.0 as usize, 25);
    assert_eq!(pid.as_str(), PRESET_NAMES[25]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_026_block_arc_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("blockArc").expect("valid preset");
    assert_eq!(pid.0 as usize, 26);
    assert_eq!(pid.as_str(), PRESET_NAMES[26]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2286000, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2286000, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2286000 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_027_border_callout1_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("borderCallout1").expect("valid preset");
    assert_eq!(pid.0 as usize, 27);
    assert_eq!(pid.as_str(), PRESET_NAMES[27]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2377440, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2377440, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 2377440 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_028_border_callout2_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("borderCallout2").expect("valid preset");
    assert_eq!(pid.0 as usize, 28);
    assert_eq!(pid.as_str(), PRESET_NAMES[28]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_029_border_callout3_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("borderCallout3").expect("valid preset");
    assert_eq!(pid.0 as usize, 29);
    assert_eq!(pid.as_str(), PRESET_NAMES[29]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_030_brace_pair_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("bracePair").expect("valid preset");
    assert_eq!(pid.0 as usize, 30);
    assert_eq!(pid.as_str(), PRESET_NAMES[30]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_031_bracket_pair_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("bracketPair").expect("valid preset");
    assert_eq!(pid.0 as usize, 31);
    assert_eq!(pid.as_str(), PRESET_NAMES[31]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_032_callout1_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("callout1").expect("valid preset");
    assert_eq!(pid.0 as usize, 32);
    assert_eq!(pid.as_str(), PRESET_NAMES[32]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_033_callout2_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("callout2").expect("valid preset");
    assert_eq!(pid.0 as usize, 33);
    assert_eq!(pid.as_str(), PRESET_NAMES[33]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2286000, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2286000, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 2286000 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_034_callout3_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("callout3").expect("valid preset");
    assert_eq!(pid.0 as usize, 34);
    assert_eq!(pid.as_str(), PRESET_NAMES[34]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2377440, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2377440, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2377440 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_035_can_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("can").expect("valid preset");
    assert_eq!(pid.0 as usize, 35);
    assert_eq!(pid.as_str(), PRESET_NAMES[35]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_036_chart_plus_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("chartPlus").expect("valid preset");
    assert_eq!(pid.0 as usize, 36);
    assert_eq!(pid.as_str(), PRESET_NAMES[36]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_037_chart_star_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("chartStar").expect("valid preset");
    assert_eq!(pid.0 as usize, 37);
    assert_eq!(pid.as_str(), PRESET_NAMES[37]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_038_chart_x_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("chartX").expect("valid preset");
    assert_eq!(pid.0 as usize, 38);
    assert_eq!(pid.as_str(), PRESET_NAMES[38]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_039_chevron_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("chevron").expect("valid preset");
    assert_eq!(pid.0 as usize, 39);
    assert_eq!(pid.as_str(), PRESET_NAMES[39]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_040_chord_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("chord").expect("valid preset");
    assert_eq!(pid.0 as usize, 40);
    assert_eq!(pid.as_str(), PRESET_NAMES[40]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2286000, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2286000, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2286000 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_041_circular_arrow_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("circularArrow").expect("valid preset");
    assert_eq!(pid.0 as usize, 41);
    assert_eq!(pid.as_str(), PRESET_NAMES[41]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2377440, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2377440, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2377440 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_042_cloud_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("cloud").expect("valid preset");
    assert_eq!(pid.0 as usize, 42);
    assert_eq!(pid.as_str(), PRESET_NAMES[42]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_043_cloud_callout_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("cloudCallout").expect("valid preset");
    assert_eq!(pid.0 as usize, 43);
    assert_eq!(pid.as_str(), PRESET_NAMES[43]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_044_corner_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("corner").expect("valid preset");
    assert_eq!(pid.0 as usize, 44);
    assert_eq!(pid.as_str(), PRESET_NAMES[44]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_045_corner_tabs_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("cornerTabs").expect("valid preset");
    assert_eq!(pid.0 as usize, 45);
    assert_eq!(pid.as_str(), PRESET_NAMES[45]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_046_cube_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("cube").expect("valid preset");
    assert_eq!(pid.0 as usize, 46);
    assert_eq!(pid.as_str(), PRESET_NAMES[46]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_047_curved_connector2_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("curvedConnector2").expect("valid preset");
    assert_eq!(pid.0 as usize, 47);
    assert_eq!(pid.as_str(), PRESET_NAMES[47]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2286000, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2286000, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 2286000 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_048_curved_connector3_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("curvedConnector3").expect("valid preset");
    assert_eq!(pid.0 as usize, 48);
    assert_eq!(pid.as_str(), PRESET_NAMES[48]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2377440, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2377440, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 2377440 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_049_curved_connector4_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("curvedConnector4").expect("valid preset");
    assert_eq!(pid.0 as usize, 49);
    assert_eq!(pid.as_str(), PRESET_NAMES[49]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_050_curved_connector5_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("curvedConnector5").expect("valid preset");
    assert_eq!(pid.0 as usize, 50);
    assert_eq!(pid.as_str(), PRESET_NAMES[50]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_051_curved_down_arrow_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("curvedDownArrow").expect("valid preset");
    assert_eq!(pid.0 as usize, 51);
    assert_eq!(pid.as_str(), PRESET_NAMES[51]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_052_curved_left_arrow_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("curvedLeftArrow").expect("valid preset");
    assert_eq!(pid.0 as usize, 52);
    assert_eq!(pid.as_str(), PRESET_NAMES[52]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_053_curved_right_arrow_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("curvedRightArrow").expect("valid preset");
    assert_eq!(pid.0 as usize, 53);
    assert_eq!(pid.as_str(), PRESET_NAMES[53]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_054_curved_up_arrow_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("curvedUpArrow").expect("valid preset");
    assert_eq!(pid.0 as usize, 54);
    assert_eq!(pid.as_str(), PRESET_NAMES[54]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2286000, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2286000, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2286000 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_055_decagon_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("decagon").expect("valid preset");
    assert_eq!(pid.0 as usize, 55);
    assert_eq!(pid.as_str(), PRESET_NAMES[55]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2377440, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2377440, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2377440 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_056_diag_stripe_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("diagStripe").expect("valid preset");
    assert_eq!(pid.0 as usize, 56);
    assert_eq!(pid.as_str(), PRESET_NAMES[56]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_057_diamond_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("diamond").expect("valid preset");
    assert_eq!(pid.0 as usize, 57);
    assert_eq!(pid.as_str(), PRESET_NAMES[57]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_058_dodecagon_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("dodecagon").expect("valid preset");
    assert_eq!(pid.0 as usize, 58);
    assert_eq!(pid.as_str(), PRESET_NAMES[58]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_059_donut_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("donut").expect("valid preset");
    assert_eq!(pid.0 as usize, 59);
    assert_eq!(pid.as_str(), PRESET_NAMES[59]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_060_double_wave_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("doubleWave").expect("valid preset");
    assert_eq!(pid.0 as usize, 60);
    assert_eq!(pid.as_str(), PRESET_NAMES[60]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_061_down_arrow_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("downArrow").expect("valid preset");
    assert_eq!(pid.0 as usize, 61);
    assert_eq!(pid.as_str(), PRESET_NAMES[61]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2286000, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2286000, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2286000 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_062_down_arrow_callout_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("downArrowCallout").expect("valid preset");
    assert_eq!(pid.0 as usize, 62);
    assert_eq!(pid.as_str(), PRESET_NAMES[62]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2377440, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2377440, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 2377440 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_063_ellipse_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("ellipse").expect("valid preset");
    assert_eq!(pid.0 as usize, 63);
    assert_eq!(pid.as_str(), PRESET_NAMES[63]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_064_ellipse_ribbon_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("ellipseRibbon").expect("valid preset");
    assert_eq!(pid.0 as usize, 64);
    assert_eq!(pid.as_str(), PRESET_NAMES[64]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_065_ellipse_ribbon2_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("ellipseRibbon2").expect("valid preset");
    assert_eq!(pid.0 as usize, 65);
    assert_eq!(pid.as_str(), PRESET_NAMES[65]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_066_flow_chart_alternate_process_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartAlternateProcess").expect("valid preset");
    assert_eq!(pid.0 as usize, 66);
    assert_eq!(pid.as_str(), PRESET_NAMES[66]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_067_flow_chart_collate_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartCollate").expect("valid preset");
    assert_eq!(pid.0 as usize, 67);
    assert_eq!(pid.as_str(), PRESET_NAMES[67]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_068_flow_chart_connector_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartConnector").expect("valid preset");
    assert_eq!(pid.0 as usize, 68);
    assert_eq!(pid.as_str(), PRESET_NAMES[68]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2286000, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2286000, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 2286000 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_069_flow_chart_decision_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartDecision").expect("valid preset");
    assert_eq!(pid.0 as usize, 69);
    assert_eq!(pid.as_str(), PRESET_NAMES[69]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2377440, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2377440, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2377440 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_070_flow_chart_delay_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartDelay").expect("valid preset");
    assert_eq!(pid.0 as usize, 70);
    assert_eq!(pid.as_str(), PRESET_NAMES[70]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_071_flow_chart_display_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartDisplay").expect("valid preset");
    assert_eq!(pid.0 as usize, 71);
    assert_eq!(pid.as_str(), PRESET_NAMES[71]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_072_flow_chart_document_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartDocument").expect("valid preset");
    assert_eq!(pid.0 as usize, 72);
    assert_eq!(pid.as_str(), PRESET_NAMES[72]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_073_flow_chart_extract_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartExtract").expect("valid preset");
    assert_eq!(pid.0 as usize, 73);
    assert_eq!(pid.as_str(), PRESET_NAMES[73]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_074_flow_chart_input_output_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartInputOutput").expect("valid preset");
    assert_eq!(pid.0 as usize, 74);
    assert_eq!(pid.as_str(), PRESET_NAMES[74]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_075_flow_chart_internal_storage_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartInternalStorage").expect("valid preset");
    assert_eq!(pid.0 as usize, 75);
    assert_eq!(pid.as_str(), PRESET_NAMES[75]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2286000, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2286000, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2286000 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_076_flow_chart_magnetic_disk_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartMagneticDisk").expect("valid preset");
    assert_eq!(pid.0 as usize, 76);
    assert_eq!(pid.as_str(), PRESET_NAMES[76]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2377440, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2377440, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2377440 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_077_flow_chart_magnetic_drum_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartMagneticDrum").expect("valid preset");
    assert_eq!(pid.0 as usize, 77);
    assert_eq!(pid.as_str(), PRESET_NAMES[77]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_078_flow_chart_magnetic_tape_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartMagneticTape").expect("valid preset");
    assert_eq!(pid.0 as usize, 78);
    assert_eq!(pid.as_str(), PRESET_NAMES[78]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_079_flow_chart_manual_input_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartManualInput").expect("valid preset");
    assert_eq!(pid.0 as usize, 79);
    assert_eq!(pid.as_str(), PRESET_NAMES[79]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_080_flow_chart_manual_operation_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartManualOperation").expect("valid preset");
    assert_eq!(pid.0 as usize, 80);
    assert_eq!(pid.as_str(), PRESET_NAMES[80]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_081_flow_chart_merge_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartMerge").expect("valid preset");
    assert_eq!(pid.0 as usize, 81);
    assert_eq!(pid.as_str(), PRESET_NAMES[81]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_082_flow_chart_multidocument_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartMultidocument").expect("valid preset");
    assert_eq!(pid.0 as usize, 82);
    assert_eq!(pid.as_str(), PRESET_NAMES[82]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2286000, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2286000, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 2286000 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_083_flow_chart_offline_storage_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartOfflineStorage").expect("valid preset");
    assert_eq!(pid.0 as usize, 83);
    assert_eq!(pid.as_str(), PRESET_NAMES[83]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2377440, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2377440, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 2377440 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_084_flow_chart_offpage_connector_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartOffpageConnector").expect("valid preset");
    assert_eq!(pid.0 as usize, 84);
    assert_eq!(pid.as_str(), PRESET_NAMES[84]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_085_flow_chart_online_storage_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartOnlineStorage").expect("valid preset");
    assert_eq!(pid.0 as usize, 85);
    assert_eq!(pid.as_str(), PRESET_NAMES[85]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_086_flow_chart_or_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartOr").expect("valid preset");
    assert_eq!(pid.0 as usize, 86);
    assert_eq!(pid.as_str(), PRESET_NAMES[86]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_087_flow_chart_predefined_process_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartPredefinedProcess").expect("valid preset");
    assert_eq!(pid.0 as usize, 87);
    assert_eq!(pid.as_str(), PRESET_NAMES[87]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_088_flow_chart_preparation_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartPreparation").expect("valid preset");
    assert_eq!(pid.0 as usize, 88);
    assert_eq!(pid.as_str(), PRESET_NAMES[88]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_089_flow_chart_process_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartProcess").expect("valid preset");
    assert_eq!(pid.0 as usize, 89);
    assert_eq!(pid.as_str(), PRESET_NAMES[89]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2286000, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2286000, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2286000 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_090_flow_chart_punched_card_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartPunchedCard").expect("valid preset");
    assert_eq!(pid.0 as usize, 90);
    assert_eq!(pid.as_str(), PRESET_NAMES[90]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2377440, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2377440, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2377440 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_091_flow_chart_punched_tape_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartPunchedTape").expect("valid preset");
    assert_eq!(pid.0 as usize, 91);
    assert_eq!(pid.as_str(), PRESET_NAMES[91]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_092_flow_chart_sort_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartSort").expect("valid preset");
    assert_eq!(pid.0 as usize, 92);
    assert_eq!(pid.as_str(), PRESET_NAMES[92]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_093_flow_chart_summing_junction_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartSummingJunction").expect("valid preset");
    assert_eq!(pid.0 as usize, 93);
    assert_eq!(pid.as_str(), PRESET_NAMES[93]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_094_flow_chart_terminator_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("flowChartTerminator").expect("valid preset");
    assert_eq!(pid.0 as usize, 94);
    assert_eq!(pid.as_str(), PRESET_NAMES[94]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_095_folded_corner_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("foldedCorner").expect("valid preset");
    assert_eq!(pid.0 as usize, 95);
    assert_eq!(pid.as_str(), PRESET_NAMES[95]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_096_frame_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("frame").expect("valid preset");
    assert_eq!(pid.0 as usize, 96);
    assert_eq!(pid.as_str(), PRESET_NAMES[96]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2286000, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2286000, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2286000 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_097_funnel_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("funnel").expect("valid preset");
    assert_eq!(pid.0 as usize, 97);
    assert_eq!(pid.as_str(), PRESET_NAMES[97]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2377440, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2377440, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 2377440 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_098_gear6_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("gear6").expect("valid preset");
    assert_eq!(pid.0 as usize, 98);
    assert_eq!(pid.as_str(), PRESET_NAMES[98]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_099_gear9_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("gear9").expect("valid preset");
    assert_eq!(pid.0 as usize, 99);
    assert_eq!(pid.as_str(), PRESET_NAMES[99]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_100_half_frame_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("halfFrame").expect("valid preset");
    assert_eq!(pid.0 as usize, 100);
    assert_eq!(pid.as_str(), PRESET_NAMES[100]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_101_heart_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("heart").expect("valid preset");
    assert_eq!(pid.0 as usize, 101);
    assert_eq!(pid.as_str(), PRESET_NAMES[101]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_102_heptagon_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("heptagon").expect("valid preset");
    assert_eq!(pid.0 as usize, 102);
    assert_eq!(pid.as_str(), PRESET_NAMES[102]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_103_hexagon_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("hexagon").expect("valid preset");
    assert_eq!(pid.0 as usize, 103);
    assert_eq!(pid.as_str(), PRESET_NAMES[103]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2286000, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2286000, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 2286000 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_104_home_plate_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("homePlate").expect("valid preset");
    assert_eq!(pid.0 as usize, 104);
    assert_eq!(pid.as_str(), PRESET_NAMES[104]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2377440, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2377440, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2377440 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_105_horizontal_scroll_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("horizontalScroll").expect("valid preset");
    assert_eq!(pid.0 as usize, 105);
    assert_eq!(pid.as_str(), PRESET_NAMES[105]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_106_irregular_seal1_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("irregularSeal1").expect("valid preset");
    assert_eq!(pid.0 as usize, 106);
    assert_eq!(pid.as_str(), PRESET_NAMES[106]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_107_irregular_seal2_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("irregularSeal2").expect("valid preset");
    assert_eq!(pid.0 as usize, 107);
    assert_eq!(pid.as_str(), PRESET_NAMES[107]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_108_left_arrow_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("leftArrow").expect("valid preset");
    assert_eq!(pid.0 as usize, 108);
    assert_eq!(pid.as_str(), PRESET_NAMES[108]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_109_left_arrow_callout_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("leftArrowCallout").expect("valid preset");
    assert_eq!(pid.0 as usize, 109);
    assert_eq!(pid.as_str(), PRESET_NAMES[109]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_110_left_brace_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("leftBrace").expect("valid preset");
    assert_eq!(pid.0 as usize, 110);
    assert_eq!(pid.as_str(), PRESET_NAMES[110]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2286000, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2286000, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2286000 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_111_left_bracket_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("leftBracket").expect("valid preset");
    assert_eq!(pid.0 as usize, 111);
    assert_eq!(pid.as_str(), PRESET_NAMES[111]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2377440, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2377440, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2377440 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_112_left_circular_arrow_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("leftCircularArrow").expect("valid preset");
    assert_eq!(pid.0 as usize, 112);
    assert_eq!(pid.as_str(), PRESET_NAMES[112]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_113_left_right_arrow_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("leftRightArrow").expect("valid preset");
    assert_eq!(pid.0 as usize, 113);
    assert_eq!(pid.as_str(), PRESET_NAMES[113]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_114_left_right_arrow_callout_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("leftRightArrowCallout").expect("valid preset");
    assert_eq!(pid.0 as usize, 114);
    assert_eq!(pid.as_str(), PRESET_NAMES[114]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_115_left_right_circular_arrow_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("leftRightCircularArrow").expect("valid preset");
    assert_eq!(pid.0 as usize, 115);
    assert_eq!(pid.as_str(), PRESET_NAMES[115]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_116_left_right_ribbon_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("leftRightRibbon").expect("valid preset");
    assert_eq!(pid.0 as usize, 116);
    assert_eq!(pid.as_str(), PRESET_NAMES[116]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_117_left_right_up_arrow_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("leftRightUpArrow").expect("valid preset");
    assert_eq!(pid.0 as usize, 117);
    assert_eq!(pid.as_str(), PRESET_NAMES[117]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2286000, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2286000, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 2286000 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_118_left_up_arrow_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("leftUpArrow").expect("valid preset");
    assert_eq!(pid.0 as usize, 118);
    assert_eq!(pid.as_str(), PRESET_NAMES[118]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2377440, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2377440, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 2377440 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_119_lightning_bolt_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("lightningBolt").expect("valid preset");
    assert_eq!(pid.0 as usize, 119);
    assert_eq!(pid.as_str(), PRESET_NAMES[119]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_120_line_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("line").expect("valid preset");
    assert_eq!(pid.0 as usize, 120);
    assert_eq!(pid.as_str(), PRESET_NAMES[120]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_121_line_inv_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("lineInv").expect("valid preset");
    assert_eq!(pid.0 as usize, 121);
    assert_eq!(pid.as_str(), PRESET_NAMES[121]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_122_math_divide_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("mathDivide").expect("valid preset");
    assert_eq!(pid.0 as usize, 122);
    assert_eq!(pid.as_str(), PRESET_NAMES[122]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_123_math_equal_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("mathEqual").expect("valid preset");
    assert_eq!(pid.0 as usize, 123);
    assert_eq!(pid.as_str(), PRESET_NAMES[123]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_124_math_minus_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("mathMinus").expect("valid preset");
    assert_eq!(pid.0 as usize, 124);
    assert_eq!(pid.as_str(), PRESET_NAMES[124]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2286000, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2286000, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2286000 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_125_math_multiply_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("mathMultiply").expect("valid preset");
    assert_eq!(pid.0 as usize, 125);
    assert_eq!(pid.as_str(), PRESET_NAMES[125]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2377440, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2377440, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2377440 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_126_math_not_equal_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("mathNotEqual").expect("valid preset");
    assert_eq!(pid.0 as usize, 126);
    assert_eq!(pid.as_str(), PRESET_NAMES[126]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_127_math_plus_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("mathPlus").expect("valid preset");
    assert_eq!(pid.0 as usize, 127);
    assert_eq!(pid.as_str(), PRESET_NAMES[127]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_128_moon_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("moon").expect("valid preset");
    assert_eq!(pid.0 as usize, 128);
    assert_eq!(pid.as_str(), PRESET_NAMES[128]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_129_no_smoking_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("noSmoking").expect("valid preset");
    assert_eq!(pid.0 as usize, 129);
    assert_eq!(pid.as_str(), PRESET_NAMES[129]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_130_non_isosceles_trapezoid_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("nonIsoscelesTrapezoid").expect("valid preset");
    assert_eq!(pid.0 as usize, 130);
    assert_eq!(pid.as_str(), PRESET_NAMES[130]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_131_notched_right_arrow_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("notchedRightArrow").expect("valid preset");
    assert_eq!(pid.0 as usize, 131);
    assert_eq!(pid.as_str(), PRESET_NAMES[131]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2286000, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2286000, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2286000 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_132_octagon_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("octagon").expect("valid preset");
    assert_eq!(pid.0 as usize, 132);
    assert_eq!(pid.as_str(), PRESET_NAMES[132]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2377440, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2377440, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 2377440 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_133_parallelogram_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("parallelogram").expect("valid preset");
    assert_eq!(pid.0 as usize, 133);
    assert_eq!(pid.as_str(), PRESET_NAMES[133]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_134_pentagon_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("pentagon").expect("valid preset");
    assert_eq!(pid.0 as usize, 134);
    assert_eq!(pid.as_str(), PRESET_NAMES[134]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_135_pie_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("pie").expect("valid preset");
    assert_eq!(pid.0 as usize, 135);
    assert_eq!(pid.as_str(), PRESET_NAMES[135]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_136_pie_wedge_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("pieWedge").expect("valid preset");
    assert_eq!(pid.0 as usize, 136);
    assert_eq!(pid.as_str(), PRESET_NAMES[136]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_137_plaque_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("plaque").expect("valid preset");
    assert_eq!(pid.0 as usize, 137);
    assert_eq!(pid.as_str(), PRESET_NAMES[137]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_138_plaque_tabs_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("plaqueTabs").expect("valid preset");
    assert_eq!(pid.0 as usize, 138);
    assert_eq!(pid.as_str(), PRESET_NAMES[138]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2286000, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2286000, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 2286000 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_139_plus_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("plus").expect("valid preset");
    assert_eq!(pid.0 as usize, 139);
    assert_eq!(pid.as_str(), PRESET_NAMES[139]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2377440, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2377440, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2377440 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_140_quad_arrow_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("quadArrow").expect("valid preset");
    assert_eq!(pid.0 as usize, 140);
    assert_eq!(pid.as_str(), PRESET_NAMES[140]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_141_quad_arrow_callout_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("quadArrowCallout").expect("valid preset");
    assert_eq!(pid.0 as usize, 141);
    assert_eq!(pid.as_str(), PRESET_NAMES[141]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_142_rect_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("rect").expect("valid preset");
    assert_eq!(pid.0 as usize, 142);
    assert_eq!(pid.as_str(), PRESET_NAMES[142]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_143_ribbon_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("ribbon").expect("valid preset");
    assert_eq!(pid.0 as usize, 143);
    assert_eq!(pid.as_str(), PRESET_NAMES[143]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_144_ribbon2_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("ribbon2").expect("valid preset");
    assert_eq!(pid.0 as usize, 144);
    assert_eq!(pid.as_str(), PRESET_NAMES[144]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_145_right_arrow_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("rightArrow").expect("valid preset");
    assert_eq!(pid.0 as usize, 145);
    assert_eq!(pid.as_str(), PRESET_NAMES[145]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2286000, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2286000, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2286000 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_146_right_arrow_callout_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("rightArrowCallout").expect("valid preset");
    assert_eq!(pid.0 as usize, 146);
    assert_eq!(pid.as_str(), PRESET_NAMES[146]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2377440, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2377440, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2377440 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_147_right_brace_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("rightBrace").expect("valid preset");
    assert_eq!(pid.0 as usize, 147);
    assert_eq!(pid.as_str(), PRESET_NAMES[147]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_148_right_bracket_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("rightBracket").expect("valid preset");
    assert_eq!(pid.0 as usize, 148);
    assert_eq!(pid.as_str(), PRESET_NAMES[148]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_149_round1_rect_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("round1Rect").expect("valid preset");
    assert_eq!(pid.0 as usize, 149);
    assert_eq!(pid.as_str(), PRESET_NAMES[149]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_150_round2_diag_rect_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("round2DiagRect").expect("valid preset");
    assert_eq!(pid.0 as usize, 150);
    assert_eq!(pid.as_str(), PRESET_NAMES[150]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_151_round2_same_rect_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("round2SameRect").expect("valid preset");
    assert_eq!(pid.0 as usize, 151);
    assert_eq!(pid.as_str(), PRESET_NAMES[151]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_152_round_rect_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("roundRect").expect("valid preset");
    assert_eq!(pid.0 as usize, 152);
    assert_eq!(pid.as_str(), PRESET_NAMES[152]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2286000, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2286000, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 2286000 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_153_rt_triangle_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("rtTriangle").expect("valid preset");
    assert_eq!(pid.0 as usize, 153);
    assert_eq!(pid.as_str(), PRESET_NAMES[153]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2377440, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2377440, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 2377440 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_154_smiley_face_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("smileyFace").expect("valid preset");
    assert_eq!(pid.0 as usize, 154);
    assert_eq!(pid.as_str(), PRESET_NAMES[154]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_155_snip1_rect_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("snip1Rect").expect("valid preset");
    assert_eq!(pid.0 as usize, 155);
    assert_eq!(pid.as_str(), PRESET_NAMES[155]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_156_snip2_diag_rect_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("snip2DiagRect").expect("valid preset");
    assert_eq!(pid.0 as usize, 156);
    assert_eq!(pid.as_str(), PRESET_NAMES[156]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_157_snip2_same_rect_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("snip2SameRect").expect("valid preset");
    assert_eq!(pid.0 as usize, 157);
    assert_eq!(pid.as_str(), PRESET_NAMES[157]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_158_snip_round_rect_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("snipRoundRect").expect("valid preset");
    assert_eq!(pid.0 as usize, 158);
    assert_eq!(pid.as_str(), PRESET_NAMES[158]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_159_square_tabs_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("squareTabs").expect("valid preset");
    assert_eq!(pid.0 as usize, 159);
    assert_eq!(pid.as_str(), PRESET_NAMES[159]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2286000, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2286000, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2286000 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_160_star10_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("star10").expect("valid preset");
    assert_eq!(pid.0 as usize, 160);
    assert_eq!(pid.as_str(), PRESET_NAMES[160]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2377440, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2377440, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2377440 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_161_star12_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("star12").expect("valid preset");
    assert_eq!(pid.0 as usize, 161);
    assert_eq!(pid.as_str(), PRESET_NAMES[161]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_162_star16_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("star16").expect("valid preset");
    assert_eq!(pid.0 as usize, 162);
    assert_eq!(pid.as_str(), PRESET_NAMES[162]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_163_star24_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("star24").expect("valid preset");
    assert_eq!(pid.0 as usize, 163);
    assert_eq!(pid.as_str(), PRESET_NAMES[163]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_164_star32_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("star32").expect("valid preset");
    assert_eq!(pid.0 as usize, 164);
    assert_eq!(pid.as_str(), PRESET_NAMES[164]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_165_star4_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("star4").expect("valid preset");
    assert_eq!(pid.0 as usize, 165);
    assert_eq!(pid.as_str(), PRESET_NAMES[165]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_166_star5_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("star5").expect("valid preset");
    assert_eq!(pid.0 as usize, 166);
    assert_eq!(pid.as_str(), PRESET_NAMES[166]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2286000, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2286000, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2286000 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_167_star6_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("star6").expect("valid preset");
    assert_eq!(pid.0 as usize, 167);
    assert_eq!(pid.as_str(), PRESET_NAMES[167]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2377440, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2377440, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 2377440 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_168_star7_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("star7").expect("valid preset");
    assert_eq!(pid.0 as usize, 168);
    assert_eq!(pid.as_str(), PRESET_NAMES[168]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_169_star8_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("star8").expect("valid preset");
    assert_eq!(pid.0 as usize, 169);
    assert_eq!(pid.as_str(), PRESET_NAMES[169]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_170_straight_connector1_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("straightConnector1").expect("valid preset");
    assert_eq!(pid.0 as usize, 170);
    assert_eq!(pid.as_str(), PRESET_NAMES[170]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_171_striped_right_arrow_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("stripedRightArrow").expect("valid preset");
    assert_eq!(pid.0 as usize, 171);
    assert_eq!(pid.as_str(), PRESET_NAMES[171]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_172_sun_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("sun").expect("valid preset");
    assert_eq!(pid.0 as usize, 172);
    assert_eq!(pid.as_str(), PRESET_NAMES[172]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_173_swoosh_arrow_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("swooshArrow").expect("valid preset");
    assert_eq!(pid.0 as usize, 173);
    assert_eq!(pid.as_str(), PRESET_NAMES[173]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2286000, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2286000, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 2286000 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_174_teardrop_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("teardrop").expect("valid preset");
    assert_eq!(pid.0 as usize, 174);
    assert_eq!(pid.as_str(), PRESET_NAMES[174]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2377440, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2377440, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2377440 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_175_trapezoid_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("trapezoid").expect("valid preset");
    assert_eq!(pid.0 as usize, 175);
    assert_eq!(pid.as_str(), PRESET_NAMES[175]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_176_triangle_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("triangle").expect("valid preset");
    assert_eq!(pid.0 as usize, 176);
    assert_eq!(pid.as_str(), PRESET_NAMES[176]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_177_up_arrow_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("upArrow").expect("valid preset");
    assert_eq!(pid.0 as usize, 177);
    assert_eq!(pid.as_str(), PRESET_NAMES[177]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_178_up_arrow_callout_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("upArrowCallout").expect("valid preset");
    assert_eq!(pid.0 as usize, 178);
    assert_eq!(pid.as_str(), PRESET_NAMES[178]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_179_up_down_arrow_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("upDownArrow").expect("valid preset");
    assert_eq!(pid.0 as usize, 179);
    assert_eq!(pid.as_str(), PRESET_NAMES[179]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_180_up_down_arrow_callout_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("upDownArrowCallout").expect("valid preset");
    assert_eq!(pid.0 as usize, 180);
    assert_eq!(pid.as_str(), PRESET_NAMES[180]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2286000, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2286000, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2286000 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_181_uturn_arrow_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("uturnArrow").expect("valid preset");
    assert_eq!(pid.0 as usize, 181);
    assert_eq!(pid.as_str(), PRESET_NAMES[181]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2377440, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2377440, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2377440 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_182_vertical_scroll_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("verticalScroll").expect("valid preset");
    assert_eq!(pid.0 as usize, 182);
    assert_eq!(pid.as_str(), PRESET_NAMES[182]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1828800, 1554480, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1828800, 1554480, &[]);
    let k2 = compute_geom_cse_key(pid, 1828800 + 9525, 1554480, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_183_wave_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("wave").expect("valid preset");
    assert_eq!(pid.0 as usize, 183);
    assert_eq!(pid.as_str(), PRESET_NAMES[183]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 1920240, 1645920, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 1920240, 1645920, &[]);
    let k2 = compute_geom_cse_key(pid, 1920240 + 9525, 1645920, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_184_wedge_ellipse_callout_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("wedgeEllipseCallout").expect("valid preset");
    assert_eq!(pid.0 as usize, 184);
    assert_eq!(pid.as_str(), PRESET_NAMES[184]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2011680, 1737360, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2011680, 1737360, &[]);
    let k2 = compute_geom_cse_key(pid, 2011680 + 9525, 1737360, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_185_wedge_rect_callout_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("wedgeRectCallout").expect("valid preset");
    assert_eq!(pid.0 as usize, 185);
    assert_eq!(pid.as_str(), PRESET_NAMES[185]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2103120, 1371600, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2103120, 1371600, &[]);
    let k2 = compute_geom_cse_key(pid, 2103120 + 9525, 1371600, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn preset_186_wedge_round_rect_callout_compiles_finite_contours_and_svg() {
    assert_eq!(PRESET_COUNT, 187);
    let pid = PresetId::from_name("wedgeRoundRectCallout").expect("valid preset");
    assert_eq!(pid.0 as usize, 186);
    assert_eq!(pid.as_str(), PRESET_NAMES[186]);
    let mut arena = PathArena::with_capacity(64, 256);
    let pref = compile_preset_into_arena(pid, 2194560, 1463040, &[], &mut arena);
    let spans = arena.subpaths_of(pref).to_vec();
    assert!(!spans.is_empty());
    let mut total_pts = 0usize;
    let mut svg_len = 0usize;
    for sp in spans {
        let svg = arena.format_subpath_svg(sp, 1.0 / 9525.0);
        svg_len += svg.len();
        let contours = arena.flatten_subpath(sp, 1.0 / 9525.0, 0.35);
        for c in contours {
            for &(x, y) in &c.points {
                assert!(x.is_finite() && y.is_finite());
                total_pts += 1;
            }
        }
    }
    assert!(total_pts >= 2);
    assert!(svg_len >= 4);
    let k1 = compute_geom_cse_key(pid, 2194560, 1463040, &[]);
    let k2 = compute_geom_cse_key(pid, 2194560 + 9525, 1463040, &[]);
    assert_ne!(k1, k2);
}

#[test]
fn custgeom_formula_00_val_const() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:avLst/><a:gdLst><a:gd name="g1" fmla="val 50000"/></a:gdLst><a:pathLst><a:path w="100000" h="100000"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="g1" y="50000"/></a:lnTo><a:lnTo><a:pt x="0" y="100000"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let spans = arena.subpaths_of(pref).to_vec();
    assert_eq!(spans.len(), 1);
    let contours = arena.flatten_subpath(spans[0], 1.0, 0.5);
    assert_eq!(contours.len(), 1);
    let x1 = contours[0].points[1].0.round() as i64;
    assert!((x1 - (50000i64)).abs() <= 2);
}

#[test]
fn custgeom_formula_01_add_sub_pos() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:avLst/><a:gdLst><a:gd name="g1" fmla="+- 100000 50000 20000"/></a:gdLst><a:pathLst><a:path w="100000" h="100000"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="g1" y="50000"/></a:lnTo><a:lnTo><a:pt x="0" y="100000"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let spans = arena.subpaths_of(pref).to_vec();
    assert_eq!(spans.len(), 1);
    let contours = arena.flatten_subpath(spans[0], 1.0, 0.5);
    assert_eq!(contours.len(), 1);
    let x1 = contours[0].points[1].0.round() as i64;
    assert!((x1 - (130000i64)).abs() <= 2);
}

#[test]
fn custgeom_formula_02_add_sub_neg() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:avLst/><a:gdLst><a:gd name="g1" fmla="+- 20000 10000 50000"/></a:gdLst><a:pathLst><a:path w="100000" h="100000"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="g1" y="50000"/></a:lnTo><a:lnTo><a:pt x="0" y="100000"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let spans = arena.subpaths_of(pref).to_vec();
    assert_eq!(spans.len(), 1);
    let contours = arena.flatten_subpath(spans[0], 1.0, 0.5);
    assert_eq!(contours.len(), 1);
    let x1 = contours[0].points[1].0.round() as i64;
    assert!((x1 - (-20000i64)).abs() <= 2);
}

#[test]
fn custgeom_formula_03_mul_div_basic() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:avLst/><a:gdLst><a:gd name="g1" fmla="*/ 100000 3 4"/></a:gdLst><a:pathLst><a:path w="100000" h="100000"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="g1" y="50000"/></a:lnTo><a:lnTo><a:pt x="0" y="100000"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let spans = arena.subpaths_of(pref).to_vec();
    assert_eq!(spans.len(), 1);
    let contours = arena.flatten_subpath(spans[0], 1.0, 0.5);
    assert_eq!(contours.len(), 1);
    let x1 = contours[0].points[1].0.round() as i64;
    assert!((x1 - (75000i64)).abs() <= 2);
}

#[test]
fn custgeom_formula_04_mul_div_zero_safe() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:avLst/><a:gdLst><a:gd name="g1" fmla="*/ 100000 3 0"/></a:gdLst><a:pathLst><a:path w="100000" h="100000"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="g1" y="50000"/></a:lnTo><a:lnTo><a:pt x="0" y="100000"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let spans = arena.subpaths_of(pref).to_vec();
    assert_eq!(spans.len(), 1);
    let contours = arena.flatten_subpath(spans[0], 1.0, 0.5);
    assert_eq!(contours.len(), 1);
    let x1 = contours[0].points[1].0.round() as i64;
    assert!((x1 - (0i64)).abs() <= 2);
}

#[test]
fn custgeom_formula_05_ifelse_gt_zero() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:avLst/><a:gdLst><a:gd name="g1" fmla="?: 5 12345 67890"/></a:gdLst><a:pathLst><a:path w="100000" h="100000"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="g1" y="50000"/></a:lnTo><a:lnTo><a:pt x="0" y="100000"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let spans = arena.subpaths_of(pref).to_vec();
    assert_eq!(spans.len(), 1);
    let contours = arena.flatten_subpath(spans[0], 1.0, 0.5);
    assert_eq!(contours.len(), 1);
    let x1 = contours[0].points[1].0.round() as i64;
    assert!((x1 - (12345i64)).abs() <= 2);
}

#[test]
fn custgeom_formula_06_ifelse_zero() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:avLst/><a:gdLst><a:gd name="g1" fmla="?: 0 12345 67890"/></a:gdLst><a:pathLst><a:path w="100000" h="100000"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="g1" y="50000"/></a:lnTo><a:lnTo><a:pt x="0" y="100000"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let spans = arena.subpaths_of(pref).to_vec();
    assert_eq!(spans.len(), 1);
    let contours = arena.flatten_subpath(spans[0], 1.0, 0.5);
    assert_eq!(contours.len(), 1);
    let x1 = contours[0].points[1].0.round() as i64;
    assert!((x1 - (67890i64)).abs() <= 2);
}

#[test]
fn custgeom_formula_07_ifelse_neg() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:avLst/><a:gdLst><a:gd name="g1" fmla="?: -9 12345 67890"/></a:gdLst><a:pathLst><a:path w="100000" h="100000"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="g1" y="50000"/></a:lnTo><a:lnTo><a:pt x="0" y="100000"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let spans = arena.subpaths_of(pref).to_vec();
    assert_eq!(spans.len(), 1);
    let contours = arena.flatten_subpath(spans[0], 1.0, 0.5);
    assert_eq!(contours.len(), 1);
    let x1 = contours[0].points[1].0.round() as i64;
    assert!((x1 - (67890i64)).abs() <= 2);
}

#[test]
fn custgeom_formula_08_abs_neg() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:avLst/><a:gdLst><a:gd name="g1" fmla="abs -45678"/></a:gdLst><a:pathLst><a:path w="100000" h="100000"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="g1" y="50000"/></a:lnTo><a:lnTo><a:pt x="0" y="100000"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let spans = arena.subpaths_of(pref).to_vec();
    assert_eq!(spans.len(), 1);
    let contours = arena.flatten_subpath(spans[0], 1.0, 0.5);
    assert_eq!(contours.len(), 1);
    let x1 = contours[0].points[1].0.round() as i64;
    assert!((x1 - (45678i64)).abs() <= 2);
}

#[test]
fn custgeom_formula_09_abs_pos() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:avLst/><a:gdLst><a:gd name="g1" fmla="abs 45678"/></a:gdLst><a:pathLst><a:path w="100000" h="100000"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="g1" y="50000"/></a:lnTo><a:lnTo><a:pt x="0" y="100000"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let spans = arena.subpaths_of(pref).to_vec();
    assert_eq!(spans.len(), 1);
    let contours = arena.flatten_subpath(spans[0], 1.0, 0.5);
    assert_eq!(contours.len(), 1);
    let x1 = contours[0].points[1].0.round() as i64;
    assert!((x1 - (45678i64)).abs() <= 2);
}

#[test]
fn custgeom_formula_10_min_ab() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:avLst/><a:gdLst><a:gd name="g1" fmla="min 9000 4200"/></a:gdLst><a:pathLst><a:path w="100000" h="100000"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="g1" y="50000"/></a:lnTo><a:lnTo><a:pt x="0" y="100000"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let spans = arena.subpaths_of(pref).to_vec();
    assert_eq!(spans.len(), 1);
    let contours = arena.flatten_subpath(spans[0], 1.0, 0.5);
    assert_eq!(contours.len(), 1);
    let x1 = contours[0].points[1].0.round() as i64;
    assert!((x1 - (4200i64)).abs() <= 2);
}

#[test]
fn custgeom_formula_11_max_ab() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:avLst/><a:gdLst><a:gd name="g1" fmla="max 9000 4200"/></a:gdLst><a:pathLst><a:path w="100000" h="100000"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="g1" y="50000"/></a:lnTo><a:lnTo><a:pt x="0" y="100000"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let spans = arena.subpaths_of(pref).to_vec();
    assert_eq!(spans.len(), 1);
    let contours = arena.flatten_subpath(spans[0], 1.0, 0.5);
    assert_eq!(contours.len(), 1);
    let x1 = contours[0].points[1].0.round() as i64;
    assert!((x1 - (9000i64)).abs() <= 2);
}

#[test]
fn custgeom_formula_12_pin_low() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:avLst/><a:gdLst><a:gd name="g1" fmla="pin 1000 500 5000"/></a:gdLst><a:pathLst><a:path w="100000" h="100000"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="g1" y="50000"/></a:lnTo><a:lnTo><a:pt x="0" y="100000"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let spans = arena.subpaths_of(pref).to_vec();
    assert_eq!(spans.len(), 1);
    let contours = arena.flatten_subpath(spans[0], 1.0, 0.5);
    assert_eq!(contours.len(), 1);
    let x1 = contours[0].points[1].0.round() as i64;
    assert!((x1 - (1000i64)).abs() <= 2);
}

#[test]
fn custgeom_formula_13_pin_mid() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:avLst/><a:gdLst><a:gd name="g1" fmla="pin 1000 2500 5000"/></a:gdLst><a:pathLst><a:path w="100000" h="100000"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="g1" y="50000"/></a:lnTo><a:lnTo><a:pt x="0" y="100000"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let spans = arena.subpaths_of(pref).to_vec();
    assert_eq!(spans.len(), 1);
    let contours = arena.flatten_subpath(spans[0], 1.0, 0.5);
    assert_eq!(contours.len(), 1);
    let x1 = contours[0].points[1].0.round() as i64;
    assert!((x1 - (2500i64)).abs() <= 2);
}

#[test]
fn custgeom_formula_14_pin_high() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:avLst/><a:gdLst><a:gd name="g1" fmla="pin 1000 9500 5000"/></a:gdLst><a:pathLst><a:path w="100000" h="100000"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="g1" y="50000"/></a:lnTo><a:lnTo><a:pt x="0" y="100000"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let spans = arena.subpaths_of(pref).to_vec();
    assert_eq!(spans.len(), 1);
    let contours = arena.flatten_subpath(spans[0], 1.0, 0.5);
    assert_eq!(contours.len(), 1);
    let x1 = contours[0].points[1].0.round() as i64;
    assert!((x1 - (5000i64)).abs() <= 2);
}

#[test]
fn custgeom_formula_15_sqrt_exact() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:avLst/><a:gdLst><a:gd name="g1" fmla="sqrt 10000"/></a:gdLst><a:pathLst><a:path w="100000" h="100000"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="g1" y="50000"/></a:lnTo><a:lnTo><a:pt x="0" y="100000"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let spans = arena.subpaths_of(pref).to_vec();
    assert_eq!(spans.len(), 1);
    let contours = arena.flatten_subpath(spans[0], 1.0, 0.5);
    assert_eq!(contours.len(), 1);
    let x1 = contours[0].points[1].0.round() as i64;
    assert!((x1 - (100i64)).abs() <= 2);
}

#[test]
fn custgeom_formula_16_mod_pythagorean() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:avLst/><a:gdLst><a:gd name="g1" fmla="mod 300 400 0"/></a:gdLst><a:pathLst><a:path w="100000" h="100000"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="g1" y="50000"/></a:lnTo><a:lnTo><a:pt x="0" y="100000"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let spans = arena.subpaths_of(pref).to_vec();
    assert_eq!(spans.len(), 1);
    let contours = arena.flatten_subpath(spans[0], 1.0, 0.5);
    assert_eq!(contours.len(), 1);
    let x1 = contours[0].points[1].0.round() as i64;
    assert!((x1 - (500i64)).abs() <= 2);
}

#[test]
fn custgeom_formula_17_sin_90deg() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:avLst/><a:gdLst><a:gd name="g1" fmla="sin 10000 5400000"/></a:gdLst><a:pathLst><a:path w="100000" h="100000"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="g1" y="50000"/></a:lnTo><a:lnTo><a:pt x="0" y="100000"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let spans = arena.subpaths_of(pref).to_vec();
    assert_eq!(spans.len(), 1);
    let contours = arena.flatten_subpath(spans[0], 1.0, 0.5);
    assert_eq!(contours.len(), 1);
    let x1 = contours[0].points[1].0.round() as i64;
    assert!((x1 - (10000i64)).abs() <= 2);
}

#[test]
fn custgeom_formula_18_cos_0deg() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:avLst/><a:gdLst><a:gd name="g1" fmla="cos 10000 0"/></a:gdLst><a:pathLst><a:path w="100000" h="100000"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="g1" y="50000"/></a:lnTo><a:lnTo><a:pt x="0" y="100000"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let spans = arena.subpaths_of(pref).to_vec();
    assert_eq!(spans.len(), 1);
    let contours = arena.flatten_subpath(spans[0], 1.0, 0.5);
    assert_eq!(contours.len(), 1);
    let x1 = contours[0].points[1].0.round() as i64;
    assert!((x1 - (10000i64)).abs() <= 2);
}

#[test]
fn custgeom_formula_19_cos_180deg() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:avLst/><a:gdLst><a:gd name="g1" fmla="cos 10000 10800000"/></a:gdLst><a:pathLst><a:path w="100000" h="100000"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="g1" y="50000"/></a:lnTo><a:lnTo><a:pt x="0" y="100000"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let spans = arena.subpaths_of(pref).to_vec();
    assert_eq!(spans.len(), 1);
    let contours = arena.flatten_subpath(spans[0], 1.0, 0.5);
    assert_eq!(contours.len(), 1);
    let x1 = contours[0].points[1].0.round() as i64;
    assert!((x1 - (-10000i64)).abs() <= 2);
}

#[test]
fn custgeom_formula_20_tan_45deg() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:avLst/><a:gdLst><a:gd name="g1" fmla="tan 10000 2700000"/></a:gdLst><a:pathLst><a:path w="100000" h="100000"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="g1" y="50000"/></a:lnTo><a:lnTo><a:pt x="0" y="100000"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let spans = arena.subpaths_of(pref).to_vec();
    assert_eq!(spans.len(), 1);
    let contours = arena.flatten_subpath(spans[0], 1.0, 0.5);
    assert_eq!(contours.len(), 1);
    let x1 = contours[0].points[1].0.round() as i64;
    assert!((x1 - (10000i64)).abs() <= 2);
}

#[test]
fn custgeom_formula_21_at2_quadrant1() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:avLst/><a:gdLst><a:gd name="g1" fmla="at2 1000 1000"/></a:gdLst><a:pathLst><a:path w="100000" h="100000"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="g1" y="50000"/></a:lnTo><a:lnTo><a:pt x="0" y="100000"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let spans = arena.subpaths_of(pref).to_vec();
    assert_eq!(spans.len(), 1);
    let contours = arena.flatten_subpath(spans[0], 1.0, 0.5);
    assert_eq!(contours.len(), 1);
    let x1 = contours[0].points[1].0.round() as i64;
    assert!((x1 - (2700000i64)).abs() <= 2);
}

#[test]
fn custgeom_formula_22_cat2_proj() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:avLst/><a:gdLst><a:gd name="g1" fmla="cat2 10000 1000 0"/></a:gdLst><a:pathLst><a:path w="100000" h="100000"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="g1" y="50000"/></a:lnTo><a:lnTo><a:pt x="0" y="100000"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let spans = arena.subpaths_of(pref).to_vec();
    assert_eq!(spans.len(), 1);
    let contours = arena.flatten_subpath(spans[0], 1.0, 0.5);
    assert_eq!(contours.len(), 1);
    let x1 = contours[0].points[1].0.round() as i64;
    assert!((x1 - (10000i64)).abs() <= 2);
}

#[test]
fn custgeom_formula_23_sat2_proj() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:avLst/><a:gdLst><a:gd name="g1" fmla="sat2 10000 0 1000"/></a:gdLst><a:pathLst><a:path w="100000" h="100000"><a:moveTo><a:pt x="0" y="0"/></a:moveTo><a:lnTo><a:pt x="g1" y="50000"/></a:lnTo><a:lnTo><a:pt x="0" y="100000"/></a:lnTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let spans = arena.subpaths_of(pref).to_vec();
    assert_eq!(spans.len(), 1);
    let contours = arena.flatten_subpath(spans[0], 1.0, 0.5);
    assert_eq!(contours.len(), 1);
    let x1 = contours[0].points[1].0.round() as i64;
    assert!((x1 - (10000i64)).abs() <= 2);
}

#[test]
fn subpath_flags_dml_fill_norm() {
    let fl = SubpathFlags::from_dml_attrs(Some("norm"), Some(true));
    assert_eq!(fl.shade(), SubpathShade::Norm);
    assert_eq!(fl.is_stroked(), true);
}

#[test]
fn subpath_flags_dml_fill_none() {
    let fl = SubpathFlags::from_dml_attrs(Some("none"), Some(true));
    assert_eq!(fl.shade(), SubpathShade::None);
    assert_eq!(fl.is_stroked(), true);
}

#[test]
fn subpath_flags_dml_fill_lighten() {
    let fl = SubpathFlags::from_dml_attrs(Some("lighten"), Some(false));
    assert_eq!(fl.shade(), SubpathShade::Lighten);
    assert_eq!(fl.is_stroked(), false);
}

#[test]
fn subpath_flags_dml_fill_lighten_less() {
    let fl = SubpathFlags::from_dml_attrs(Some("lightenLess"), Some(true));
    assert_eq!(fl.shade(), SubpathShade::LightenLess);
    assert_eq!(fl.is_stroked(), true);
}

#[test]
fn subpath_flags_dml_fill_darken() {
    let fl = SubpathFlags::from_dml_attrs(Some("darken"), Some(true));
    assert_eq!(fl.shade(), SubpathShade::Darken);
    assert_eq!(fl.is_stroked(), true);
}

#[test]
fn subpath_flags_dml_fill_darken_less() {
    let fl = SubpathFlags::from_dml_attrs(Some("darkenLess"), Some(false));
    assert_eq!(fl.shade(), SubpathShade::DarkenLess);
    assert_eq!(fl.is_stroked(), false);
}

#[test]
fn custgeom_curve_verb_0_quad_bezier() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:pathLst><a:path w="1000" h="1000"><a:moveTo><a:pt x="0" y="1000"/></a:moveTo><a:quadBezTo><a:pt x="500" y="0"/><a:pt x="1000" y="1000"/></a:quadBezTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let sp = arena.subpaths_of(pref)[0];
    let contours = arena.flatten_subpath(sp, 1.0, 0.25);
    assert!(contours[0].points.len() >= 5);
    let _gt = GuideTable::from_bbox(100_000, 80_000);
}

#[test]
fn custgeom_curve_verb_1_cubic_bezier() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:pathLst><a:path w="1000" h="1000"><a:moveTo><a:pt x="0" y="1000"/></a:moveTo><a:cubicBezTo><a:pt x="250" y="0"/><a:pt x="750" y="0"/><a:pt x="1000" y="1000"/></a:cubicBezTo><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let sp = arena.subpaths_of(pref)[0];
    let contours = arena.flatten_subpath(sp, 1.0, 0.25);
    assert!(contours[0].points.len() >= 5);
    let _gt = GuideTable::from_bbox(100_000, 80_000);
}

#[test]
fn custgeom_curve_verb_2_dml_arc_to() {
    let xml = r#"<a:custGeom xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:pathLst><a:path w="1000" h="1000"><a:moveTo><a:pt x="1000" y="500"/></a:moveTo><a:arcTo wR="500" hR="500" stAng="0" swAng="10800000"/><a:close/></a:path></a:pathLst></a:custGeom>"#;
    let doc = parse_xml(xml).unwrap();
    let mut arena = PathArena::with_capacity(16, 64);
    let pref = compile_custom_geometry(&doc.root, 100_000, 100_000, &mut arena).unwrap();
    let sp = arena.subpaths_of(pref)[0];
    let contours = arena.flatten_subpath(sp, 1.0, 0.25);
    assert!(contours[0].points.len() >= 5);
    let _gt = GuideTable::from_bbox(100_000, 80_000);
}
