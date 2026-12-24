// Raw-o-mat: renders a faded picture through the real pipeline with the measured fade
// correction and checks that greys come out grey again. Skipped without a GPU adapter.
//
// To look at a photo without the app, set FADE_CHECK_PHOTO (picture file) and
// FADE_CHECK_DUMP (folder): <name>-vorher.png and <name>-nachher.png are written there.
// FADE_CHECK_SIMULATE=1 fades the photo first, for photos that are not faded themselves.
use crate::adjustments::fade_correction::{analyse, to_json};
use crate::app::state::GpuImageEntry;
use crate::decode::as_shot::AsShot;
use crate::render::color_space::{srgb_decode, srgb_encode, srgb_to_working};
use crate::render::gpu::compute::IMAGE_FORMAT;
use crate::render::gpu::context::GpuContext;
use crate::render::gpu::processor::{
    GpuProcessor, GuidedNeeds, RenderOutputPrecision, RenderRequest, RenderedPixels,
};
use crate::render::gpu::retro_check::context;
use crate::render::options::RenderOptions;
use crate::render::uniforms::get_all_adjustments_from_json;
use glam::Vec3;
use half::f16;
use image::{DynamicImage, Rgb, Rgb32FImage, RgbImage};

/// A print whose cyan dye has gone: red loses most of its density, and the paper has yellowed.
fn fade(srgb: [f32; 3]) -> [f32; 3] {
    const KEPT: [f32; 3] = [0.42, 0.72, 0.80];
    const STAIN: [f32; 3] = [0.03, 0.07, 0.16];
    std::array::from_fn(|c| {
        let density = -srgb_decode(srgb[c]).max(0.004).log10();
        srgb_encode(10f32.powf(-(density * KEPT[c] + STAIN[c])))
    })
}

/// A scan as the loader keeps it: working primaries, sRGB encoded.
fn stored(scan: &RgbImage, simulate: bool) -> Rgb32FImage {
    let to_working = srgb_to_working();
    let mut out = Rgb32FImage::new(scan.width(), scan.height());
    for (x, y, pixel) in scan.enumerate_pixels() {
        let mut srgb = pixel.0.map(|v| v as f32 / 255.0);
        if simulate {
            srgb = fade(srgb);
        }
        let working = to_working * Vec3::from_array(srgb.map(srgb_decode));
        out.put_pixel(
            x,
            y,
            Rgb(working.to_array().map(|c| srgb_encode(c.max(0.0)))),
        );
    }
    out
}

fn render(context: &GpuContext, picture: &Rgb32FImage, adjustments: &serde_json::Value) -> Vec<u8> {
    let (width, height) = picture.dimensions();
    let mut data = Vec::with_capacity((width * height * 4) as usize);
    for pixel in picture.pixels() {
        for channel in pixel.0 {
            data.push(f16::from_f32(channel));
        }
        data.push(f16::from_f32(1.0));
    }
    let size = wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let texture = context.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Fade Check Source"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: IMAGE_FORMAT,
        usage: wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_DST
            | wgpu::TextureUsages::COPY_SRC
            | wgpu::TextureUsages::STORAGE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    context.queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        bytemuck::cast_slice(&data),
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(width * 8),
            rows_per_image: Some(height),
        },
        size,
    );
    let view = texture.create_view(&Default::default());
    let processor = GpuProcessor::new(context.clone(), width, height).expect("processor");
    let guided = processor.build_guided_coeffs(&view, width, height, 0, false, GuidedNeeds::ALL);
    let entry = GpuImageEntry {
        id: 1,
        texture,
        texture_view: view,
        gf_coeffs_view: guided.coeffs,
        tone_base_view: guided.tone_base,
        haze_view: guided.haze,
        airlight_view: guided.airlight,
        is_raw: 0,
        footage: false,
        needs: GuidedNeeds::ALL,
        width,
        height,
        transform_key: 1,
        source_identity: 1,
        noise_key: 0,
        scale: 1.0,
    };
    let request = RenderRequest {
        adjustments: get_all_adjustments_from_json(
            adjustments,
            false,
            AsShot::reference(),
            RenderOptions::default(),
        ),
        mask_bitmaps: &[],
        mask_cache_key: None,
        lut: None,
        roi: None,
        hsl_probe: false,
        motion_blur: Default::default(),
    };
    let mask_view = processor.mask_view(&[], width, height, None);
    let (pixels, _, _, _, _) = processor
        .run(
            &entry,
            &mask_view,
            request,
            false,
            RenderOutputPrecision::EightBit,
        )
        .expect("render");
    match pixels {
        RenderedPixels::U8(data) => data,
        RenderedPixels::U16(_) => panic!("expected 8 bit output"),
    }
}

const WIDTH: u32 = 480;
const HEIGHT: u32 = 320;
const GREY_ROWS: u32 = 80;

// Top: a grey ramp. Below: every hue at changing brightness, so the measurement
// has colour to cope with and not only the greys it is judged by.
fn test_scan() -> RgbImage {
    RgbImage::from_fn(WIDTH, HEIGHT, |x, y| {
        let u = x as f32 / (WIDTH - 1) as f32;
        if y < GREY_ROWS {
            return Rgb([(u * 255.0) as u8; 3]);
        }
        let v = (y - GREY_ROWS) as f32 / (HEIGHT - GREY_ROWS - 1) as f32;
        let hue = u * 6.0;
        let channel = |shift: f32| {
            let k = (hue + shift) % 6.0;
            1.0 - (k.min(4.0 - k)).clamp(0.0, 1.0)
        };
        let level = 0.1 + 0.85 * v;
        let mix = |c: f32| (((0.45 + 0.55 * c) * level) * 255.0) as u8;
        Rgb([mix(channel(5.0)), mix(channel(3.0)), mix(channel(1.0))])
    })
}

/// Largest difference between two channels over the grey ramp, skipping its two ends.
fn worst_cast(data: &[u8]) -> u8 {
    let mut worst = 0;
    for x in (WIDTH / 8..WIDTH * 7 / 8).step_by(8) {
        let at = ((GREY_ROWS / 2 * WIDTH + x) * 4) as usize;
        let [r, g, b] = [data[at], data[at + 1], data[at + 2]];
        worst = worst.max(r.max(g).max(b) - r.min(g).min(b));
    }
    worst
}

#[test]
fn fade_correction_turns_greys_grey_again() {
    let Some(context) = context() else {
        println!("skipped, no GPU adapter");
        return;
    };
    let picture = stored(&test_scan(), true);
    // Judged with the full mid-tone balance; the default holds some of it back.
    let mut measured = to_json(&analyse(&DynamicImage::ImageRgb32F(picture.clone()), false));
    measured["fadeMidtones"] = serde_json::json!(100);

    let before = render(&context, &picture, &serde_json::json!({}));
    let after = render(&context, &picture, &measured);
    println!(
        "cast before {}, after {}, with {measured}",
        worst_cast(&before),
        worst_cast(&after)
    );
    assert!(worst_cast(&before) > 60);
    assert!(worst_cast(&after) < 16);

    // Strength 0 must leave the picture untouched, whatever was measured.
    let mut off = measured.clone();
    off["fadeAmount"] = serde_json::json!(0);
    assert_eq!(render(&context, &picture, &off), before);

    // The correction sits ahead of exposure in effect: it must give the same
    // picture, only brighter, when exposure is raised.
    let mut exposed = measured.clone();
    exposed["exposure"] = serde_json::json!(0.5);
    assert!(worst_cast(&render(&context, &picture, &exposed)) < 20);
}

#[test]
fn fade_demo() {
    let (Ok(photo), Ok(dir)) = (
        std::env::var("FADE_CHECK_PHOTO"),
        std::env::var("FADE_CHECK_DUMP"),
    ) else {
        return;
    };
    let Some(context) = context() else {
        eprintln!("fade demo skipped: no GPU adapter");
        return;
    };
    let simulate = std::env::var("FADE_CHECK_SIMULATE").is_ok_and(|v| v == "1");
    let scan = image::open(&photo).expect("photo");
    let scan = scan
        .resize(1600, 1600, image::imageops::FilterType::Triangle)
        .to_rgb8();
    let (width, height) = scan.dimensions();
    let picture = stored(&scan, simulate);
    let measured = to_json(&analyse(&DynamicImage::ImageRgb32F(picture.clone()), false));
    eprintln!("fade demo {photo}: {measured}");
    let name = std::path::Path::new(&photo)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("bild")
        .to_string();
    let mut full = measured.clone();
    full["fadeMidtones"] = serde_json::json!(100);
    for (suffix, adjustments) in [
        ("vorher", serde_json::json!({})),
        ("nachher", measured),
        ("nachher-mitten-100", full),
    ] {
        image::RgbaImage::from_raw(width, height, render(&context, &picture, &adjustments))
            .expect("image")
            .save(format!("{dir}/{name}-{suffix}.png"))
            .expect("write png");
    }
}
