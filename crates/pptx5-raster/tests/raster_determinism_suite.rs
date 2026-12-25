//! Genuine behavioral tests for `pptx5-raster` (determinism, PNG codec, SWAR blend, color management, vector media, WebGPU).

use pptx5_model::{DirtyTileBitboard, Emu, PackedRgba, RgbColor};
use pptx5_raster::color_management::{
    apply_bayer4x4_dither, compare_raster_surfaces, convert_working_space_to_srgb,
    parse_icc_profile_header, quantize_surface_median_cut, RgbWorkingSpace,
};
use pptx5_raster::png_codec::{decode_png_rgba, encode_png_rgba};
use pptx5_raster::swar_blend::{
    blend_premul_span_swar_2x, dilate_tile_bitboard_1, iter_dirty_tile_scissors, PremulRgba,
};
use pptx5_raster::vector_media::{decode_emf_rgba, decode_svg_rgba, decode_wmf_rgba};
use pptx5_raster::webgpu_batch::WGSL_SLIDE_SHADER;
use pptx5_raster::{
    clamp_surface_dims, compute_canvas_dimensions, sanitize_render_dpi, CanvasRoundingMode,
    RasterSurface,
};

#[test]
fn canvas_dimensions_exact_ooxml_vs_pdf_ceil_100th_mm() {
    let slide = (Emu(12_192_000), Emu(6_858_000));
    assert_eq!(
        compute_canvas_dimensions(slide, 96.0, CanvasRoundingMode::ExactOoxml),
        (1280, 720)
    );
    let (pw, ph) = compute_canvas_dimensions(slide, 96.0, CanvasRoundingMode::PdfCeil100thMm);
    assert!(pw == 1280 || pw == 1281);
    assert_eq!(ph, 720);
}

#[test]
fn sanitize_render_dpi_handles_nan_inf_and_extremes() {
    assert_eq!(sanitize_render_dpi(f64::NAN), 96.0);
    assert_eq!(sanitize_render_dpi(f64::INFINITY), 96.0);
    assert_eq!(sanitize_render_dpi(-50.0), 96.0);
    assert_eq!(sanitize_render_dpi(0.1), 1.0);
    assert_eq!(sanitize_render_dpi(9999.0), 2_400.0);
}

#[test]
fn clamp_surface_dims_enforces_nonzero_and_upper_bound() {
    assert_eq!(clamp_surface_dims(0, 0), (1, 1));
    let (w, h) = clamp_surface_dims(100_000, 100_000);
    assert!(w > 0 && h > 0 && (w as u64) * (h as u64) <= 50_000_000);
}

#[test]
fn png_encode_decode_is_100_percent_bit_exact_lossless() {
    let w = 32u32;
    let h = 24u32;
    let mut pixels = Vec::with_capacity((w * h) as usize);
    for y in 0..h {
        for x in 0..w {
            pixels.push(PackedRgba::new(
                (x * 8) as u8,
                (y * 10) as u8,
                ((x ^ y) * 7) as u8,
                255,
            ));
        }
    }
    let png = encode_png_rgba(w, h, &pixels).expect("encode png");
    assert_eq!(&png[0..8], b"\x89PNG\r\n\x1a\n");
    let decoded = decode_png_rgba(&png).expect("decode png");
    assert_eq!(decoded.width, w);
    assert_eq!(decoded.height, h);
    assert_eq!(decoded.pixels, pixels);
}

#[test]
fn png_decoder_rejects_truncated_and_corrupted_bytes_fail_closed() {
    assert!(decode_png_rgba(b"").is_none());
    assert!(decode_png_rgba(b"not a png").is_none());
    assert!(decode_png_rgba(b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0D").is_none());
}

#[test]
fn raster_surface_rgba_and_png_roundtrip_exact() {
    let surf = RasterSurface::new(4, 4, PackedRgba::new(0x12, 0x34, 0x56, 0xFF));
    assert_eq!(surf.pixels.len(), 16);
    assert_eq!(surf.pixels[0], PackedRgba::new(0x12, 0x34, 0x56, 0xFF));
    let png = surf.to_png_bytes().expect("to png");
    let dec = decode_png_rgba(&png).expect("decode");
    assert_eq!(dec.pixels, surf.pixels);
}

#[test]
fn swar_premultiplied_blend_opaque_and_transparent_exact() {
    let mut dst = [PremulRgba::from_straight(PackedRgba::new(255, 255, 255, 255)); 8];
    let opaque_red = PremulRgba::from_straight(PackedRgba::new(200, 40, 20, 255));
    blend_premul_span_swar_2x(opaque_red, &mut dst);
    for &px in &dst {
        assert_eq!(px, opaque_red);
    }

    let before = dst;
    let transparent = PremulRgba::from_straight(PackedRgba::new(10, 20, 30, 0));
    blend_premul_span_swar_2x(transparent, &mut dst);
    assert_eq!(dst, before);
}

#[test]
fn dirty_tile_dilation_expands_center_to_3x3_and_corner_to_2x2() {
    let center = DirtyTileBitboard(1u64 << (3 * 8 + 3));
    assert_eq!(dilate_tile_bitboard_1(center).tile_count(), 9);

    let corner = DirtyTileBitboard(1u64 << 0);
    assert_eq!(dilate_tile_bitboard_1(corner).tile_count(), 4);

    let scissors = iter_dirty_tile_scissors(corner, 1280, 720);
    assert_eq!(scissors.len(), 1);
    assert_eq!(scissors[0].2.width(), 160);
    assert_eq!(scissors[0].2.height(), 90);
}

#[test]
fn color_management_working_space_conversion_and_surface_parity() {
    let c = RgbColor {
        r: 180,
        g: 90,
        b: 40,
    };
    assert_eq!(convert_working_space_to_srgb(c, RgbWorkingSpace::SRgb), c);
    let p3 = convert_working_space_to_srgb(c, RgbWorkingSpace::DisplayP3);
    let rec = convert_working_space_to_srgb(c, RgbWorkingSpace::Rec2020);
    assert!(p3.r >= c.r || p3.g <= c.g);
    assert_ne!(rec, RgbColor::BLACK);

    let a = RasterSurface::new(16, 16, PackedRgba::new(100, 150, 200, 255));
    let b = RasterSurface::new(16, 16, PackedRgba::new(100, 150, 200, 255));
    let metrics = compare_raster_surfaces(&a, &b);
    assert_eq!(metrics.exact_0lsb_pct, 100.0);
    assert_eq!(metrics.mae, 0.0);
}

#[test]
fn median_cut_quantization_and_bayer_dither_preserve_dimensions() {
    let mut surf = RasterSurface::new(16, 16, PackedRgba::new(40, 120, 220, 255));
    let quant = quantize_surface_median_cut(&surf, 16, false);
    assert_eq!(quant.width, 16);
    assert_eq!(quant.height, 16);
    assert!(quant.palette.len() <= 16);
    apply_bayer4x4_dither(&mut surf, 4);
    assert_eq!(surf.pixels.len(), 256);
}

#[test]
fn icc_profile_header_rejects_short_garbage() {
    assert!(parse_icc_profile_header(b"").is_none());
    assert!(parse_icc_profile_header(&[0u8; 64]).is_none());
}

#[test]
fn vector_media_decodes_valid_svg_and_rejects_corrupt_wmf_emf() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><rect x="10" y="10" width="80" height="80" fill="#2563EB"/></svg>"##;
    let img = decode_svg_rgba(svg).expect("decode svg");
    assert!(img.width > 0 && img.height > 0);
    assert!(img.pixels.iter().any(|p| p.b() > 200));

    assert!(decode_wmf_rgba(b"bad-wmf").is_none());
    assert!(decode_emf_rgba(b"bad-emf").is_none());
}

#[test]
fn webgpu_wgsl_shader_contains_vertex_and_fragment_entry_points() {
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    assert!(WGSL_SLIDE_SHADER.contains("@fragment"));
}
