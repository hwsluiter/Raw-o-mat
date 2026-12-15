// Raw-o-mat: renders a test picture through the real pipeline with a retro palette and
// checks that only palette colours come out, in whole cells. Skipped without a GPU adapter.
use crate::app::state::GpuImageEntry;
use crate::decode::as_shot::AsShot;
use crate::render::gpu::compute::IMAGE_FORMAT;
use crate::render::gpu::context::GpuContext;
use crate::render::gpu::processor::{
    GpuProcessor, GuidedNeeds, RenderOutputPrecision, RenderRequest, RenderedPixels,
};
use crate::render::options::RenderOptions;
use crate::render::uniforms::get_all_adjustments_from_json;
use half::f16;
use std::sync::Arc;

const WIDTH: u32 = 640;
const HEIGHT: u32 = 400;

fn context() -> Option<GpuContext> {
    let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle_from_env();
    descriptor.backends = if cfg!(target_os = "windows") {
        wgpu::Backends::DX12
    } else if cfg!(any(target_os = "macos", target_os = "ios")) {
        wgpu::Backends::METAL
    } else {
        wgpu::Backends::VULKAN
    };
    let instance = wgpu::Instance::new(descriptor);
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        ..Default::default()
    }))
    .ok()?;
    let info = adapter.get_info();
    let mut required_features = wgpu::Features::empty();
    if adapter
        .features()
        .contains(wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES)
    {
        required_features |= wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES;
    }
    let limits = adapter.limits();
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("Retro Check Device"),
        required_features,
        required_limits: limits.clone(),
        experimental_features: wgpu::ExperimentalFeatures::default(),
        memory_hints: wgpu::MemoryHints::Performance,
        trace: wgpu::Trace::Off,
    }))
    .ok()?;
    Some(GpuContext {
        instance,
        adapter,
        device: Arc::new(device),
        queue: Arc::new(queue),
        limits,
        backend: info.backend,
        display: Default::default(),
        viewer_display: Default::default(),
        pipelines: Default::default(),
        compute: Default::default(),
        motion_blur: Default::default(),
    })
}

// A picture with every hue, a brightness ramp and a fine pattern that the mosaic must flatten.
fn test_picture() -> Vec<f16> {
    let mut data = Vec::with_capacity((WIDTH * HEIGHT * 4) as usize);
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let u = x as f32 / (WIDTH - 1) as f32;
            let v = y as f32 / (HEIGHT - 1) as f32;
            let ripple = 0.08 * ((x as f32 * 0.9).sin() * (y as f32 * 0.7).cos());
            let hue = u * 6.0;
            let channel = |shift: f32| {
                let k = (hue + shift) % 6.0;
                1.0 - (k.min(4.0 - k)).clamp(0.0, 1.0)
            };
            let level = 0.05 + 0.9 * v;
            let mix = |c: f32| ((0.25 + 0.75 * c) * level + ripple).clamp(0.0, 1.0);
            data.push(f16::from_f32(mix(channel(5.0))));
            data.push(f16::from_f32(mix(channel(3.0))));
            data.push(f16::from_f32(mix(channel(1.0))));
            data.push(f16::from_f32(1.0));
        }
    }
    data
}

fn render(context: &GpuContext, adjustments: serde_json::Value) -> Vec<u8> {
    render_picture(context, &test_picture(), (WIDTH, HEIGHT), adjustments, 0.0)
}

// `date` is the packed capture date for the date stamp, 0.0 for none. The picture effects
// that run on the CPU are applied the way the output path does it.
fn render_picture(
    context: &GpuContext,
    picture: &[f16],
    (width, height): (u32, u32),
    adjustments: serde_json::Value,
    date: f32,
) -> Vec<u8> {
    let texture = context.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Retro Check Source"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: IMAGE_FORMAT,
        usage: wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_DST
            | wgpu::TextureUsages::COPY_SRC
            | wgpu::TextureUsages::STORAGE_BINDING,
        view_formats: &[],
    });
    context.queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        bytemuck::cast_slice(picture),
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(width * 8),
            rows_per_image: Some(height),
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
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
    };
    let mut all_adjustments = get_all_adjustments_from_json(
        &adjustments,
        false,
        AsShot::reference(),
        RenderOptions::default(),
    );
    all_adjustments.global.date_stamp = date;
    let post = crate::effects::picture_post::PicturePost::new(&all_adjustments, (width, height));
    let request = RenderRequest {
        adjustments: all_adjustments,
        mask_bitmaps: &[],
        mask_cache_key: None,
        lut: None,
        roi: None,
        hsl_probe: false,
        motion_blur: Default::default(),
    };
    let mask_view = processor.mask_view(&[], width, height, None);
    let pixelated = processor
        .pixelated(&entry, &request, &mask_view)
        .expect("pixelate pass");
    let input = pixelated.as_deref().unwrap_or(&entry);
    let (pixels, out_width, out_height, _, _) = processor
        .run(
            input,
            &mask_view,
            request,
            false,
            RenderOutputPrecision::EightBit,
        )
        .expect("render");
    assert_eq!((out_width, out_height), (width, height));
    let mut pixels = pixels;
    if let Some(post) = post {
        post.apply(&mut pixels, width, height, RenderOutputPrecision::EightBit);
    }
    match pixels {
        RenderedPixels::U8(data) => data,
        RenderedPixels::U16(_) => panic!("expected 8 bit output"),
    }
}

fn pixel(data: &[u8], x: u32, y: u32) -> [u8; 3] {
    let at = ((y * WIDTH + x) * 4) as usize;
    [data[at], data[at + 1], data[at + 2]]
}

fn near(a: [u8; 3], b: [u8; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 3)
}

fn check_palette(context: &GpuContext, id: u32, resolution: u32, palette: &[[u8; 3]]) {
    let data = render(
        context,
        serde_json::json!({
            "retroPalette": id,
            "retroResolution": resolution,
            "retroDither": 100
        }),
    );
    if let Ok(dir) = std::env::var("RETRO_CHECK_DUMP") {
        image::RgbaImage::from_raw(WIDTH, HEIGHT, data.clone())
            .unwrap()
            .save(format!("{dir}/retro-{id}.png"))
            .unwrap();
    }
    let cell = WIDTH / resolution;
    let mut used = vec![false; palette.len()];
    let mut broken_cells = 0;
    for cy in 0..HEIGHT / cell {
        for cx in 0..WIDTH / cell {
            let first = pixel(&data, cx * cell, cy * cell);
            let index = palette
                .iter()
                .position(|colour| near(first, *colour))
                .unwrap_or_else(|| panic!("palette {id}: {first:?} is not a palette colour"));
            used[index] = true;
            let flat = (0..cell)
                .flat_map(|dy| (0..cell).map(move |dx| (dx, dy)))
                .all(|(dx, dy)| near(pixel(&data, cx * cell + dx, cy * cell + dy), first));
            if !flat {
                broken_cells += 1;
            }
        }
    }
    let cells = (HEIGHT / cell) * (WIDTH / cell);
    println!(
        "palette {id}: {} of {} colours used, {broken_cells} of {cells} cells not flat",
        used.iter().filter(|u| **u).count(),
        palette.len()
    );
    assert!(used.iter().filter(|u| **u).count() >= palette.len().min(4));
    assert!(broken_cells * 100 <= cells, "too many ragged cells");
}

#[test]
fn retro_palettes_render_flat_cells_in_palette_colours() {
    let Some(context) = context() else {
        println!("skipped, no GPU adapter");
        return;
    };
    let game_boy = [
        [0x0f, 0x38, 0x0f],
        [0x30, 0x62, 0x30],
        [0x8b, 0xac, 0x0f],
        [0x9b, 0xbc, 0x0f],
    ];
    let cga = [
        [0, 0, 0],
        [0x55, 0xff, 0xff],
        [0xff, 0x55, 0xff],
        [0xff, 0xff, 0xff],
    ];
    let levels = [0x00, 0xaa, 0x55, 0xff];
    let mut ega = Vec::new();
    for index in 0..16u8 {
        let base = if index & 8 != 0 { 0x55 } else { 0 };
        let on = |bit: u8| if index & bit != 0 { 0xaa } else { 0 } + base;
        ega.push(if index == 6 {
            [0xaa, 0x55, 0x00]
        } else {
            [on(4), on(2), on(1)]
        });
    }
    let _ = levels;
    let hercules = [[0x14, 0x0a, 0x00], [0xff, 0xb0, 0x00]];
    check_palette(&context, 1, 160, &game_boy);
    check_palette(&context, 3, 64, &cga);
    check_palette(&context, 9, 80, &ega);
    check_palette(&context, 11, 320, &hercules);

    // Screens: halftone prints dark ink on light paper, the tube keeps the picture's colours.
    for id in [14, 15, 16, 17, 18, 19, 20] {
        let data = render(
            &context,
            serde_json::json!({ "retroPalette": id, "retroResolution": 64, "retroDither": 100 }),
        );
        if let Ok(dir) = std::env::var("RETRO_CHECK_DUMP") {
            image::RgbaImage::from_raw(WIDTH, HEIGHT, data.clone())
                .unwrap()
                .save(format!("{dir}/retro-{id}.png"))
                .unwrap();
        }
        let (mut paper, mut ink) = (0, 0);
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let [r, g, b] = pixel(&data, x, y);
                if r > 230 && g > 230 && b > 220 {
                    paper += 1;
                } else if r < 30 && g < 30 && b < 30 {
                    ink += 1;
                }
            }
        }
        println!("screen {id}: {paper} paper, {ink} ink pixels");
        if id == 14 {
            assert!(paper + ink > (WIDTH * HEIGHT) as usize * 6 / 10);
            assert!(paper > 1000 && ink > 1000);
        }
    }

    // Off: the picture keeps far more than a handful of colours.
    let plain = render(&context, serde_json::json!({ "retroPalette": 0 }));
    let mut colours = std::collections::HashSet::new();
    for y in (0..HEIGHT).step_by(7) {
        for x in (0..WIDTH).step_by(7) {
            colours.insert(pixel(&plain, x, y));
        }
    }
    assert!(colours.len() > 200, "{} colours", colours.len());
}

fn dump(name: &str, data: &[u8], (width, height): (u32, u32)) {
    if let Ok(dir) = std::env::var("RETRO_CHECK_DUMP") {
        image::RgbaImage::from_raw(width, height, data.to_vec())
            .unwrap()
            .save(format!("{dir}/{name}.png"))
            .unwrap();
    }
}

fn is_stamp_orange([r, g, b]: [u8; 3]) -> bool {
    r > 235 && (120..=200).contains(&g) && b < 110
}

#[test]
fn date_stamp_draws_orange_digits_in_the_bottom_right_corner() {
    let Some(context) = context() else {
        println!("skipped, no GPU adapter");
        return;
    };
    let size = (WIDTH, HEIGHT);
    let grey: Vec<f16> = (0..WIDTH * HEIGHT)
        .flat_map(|_| [0.2, 0.2, 0.2, 1.0].map(f16::from_f32))
        .collect();
    let plain = render_picture(&context, &grey, size, serde_json::json!({}), 0.0);
    let orange = |data: &[u8]| -> Vec<(u32, u32)> {
        (0..HEIGHT)
            .flat_map(|y| (0..WIDTH).map(move |x| (x, y)))
            .filter(|(x, y)| is_stamp_orange(pixel(data, *x, *y)))
            .collect()
    };
    assert!(orange(&plain).is_empty());

    // The settings only say "stamp wanted" (1.0); without a capture date nothing is drawn.
    let wanted = render_picture(
        &context,
        &grey,
        size,
        serde_json::json!({ "dateStamp": 1 }),
        1.0,
    );
    assert_eq!(wanted, plain);

    let date = crate::effects::date_stamp::pack(2026, 12, 15) as f32;
    let stamped = render_picture(&context, &grey, size, serde_json::json!({}), date);
    dump("stamp", &stamped, size);
    let lit = orange(&stamped);
    println!("date stamp: {} orange pixels", lit.len());
    assert!(lit.len() > 150, "{} orange pixels", lit.len());
    assert!(
        lit.iter()
            .all(|(x, y)| *x > WIDTH / 2 && *y > HEIGHT * 3 / 4)
    );
    // Far away from the digits the picture is untouched.
    assert_eq!(pixel(&stamped, 20, 20), pixel(&plain, 20, 20));
    assert_eq!(
        pixel(&stamped, WIDTH - 5, HEIGHT / 2),
        pixel(&plain, WIDTH - 5, HEIGHT / 2)
    );

    // An 8 lights more segments than a 1.
    let ones = render_picture(&context, &grey, size, serde_json::json!({}), 111111.0);
    let eights = render_picture(&context, &grey, size, serde_json::json!({}), 880808.0);
    assert!(orange(&eights).len() > orange(&ones).len() * 2);
}

#[test]
fn atkinson_and_pixel_sorting_run_on_the_rendered_frame() {
    let Some(context) = context() else {
        println!("skipped, no GPU adapter");
        return;
    };
    let size = (WIDTH, HEIGHT);
    let picture = test_picture();

    // Game Boy palette with the Atkinson raster: whole cells in the four greens.
    let game_boy = [
        [0x0f, 0x38, 0x0f],
        [0x30, 0x62, 0x30],
        [0x8b, 0xac, 0x0f],
        [0x9b, 0xbc, 0x0f],
    ];
    let atkinson = render_picture(
        &context,
        &picture,
        size,
        serde_json::json!({ "retroPalette": 101, "retroResolution": 160, "retroDither": 100 }),
        0.0,
    );
    dump("atkinson-101", &atkinson, size);
    let cell = WIDTH / 160;
    let mut used = [false; 4];
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let colour = pixel(&atkinson, x, y);
            let index = game_boy
                .iter()
                .position(|ink| near(colour, *ink))
                .unwrap_or_else(|| panic!("{colour:?} is not a Game Boy green"));
            used[index] = true;
            assert_eq!(colour, pixel(&atkinson, x / cell * cell, y / cell * cell));
        }
    }
    assert!(used.iter().all(|u| *u));
    // The ordered raster of the same palette gives another pattern.
    let ordered = render(
        &context,
        serde_json::json!({ "retroPalette": 1, "retroResolution": 160, "retroDither": 100 }),
    );
    assert_ne!(ordered, atkinson);

    // Pixel sorting moves pixels along their row (or column) and loses none.
    let plain = render(&context, serde_json::json!({}));
    let sorted_line = |data: &[u8], line: u32, columns: bool| -> Vec<[u8; 3]> {
        let mut pixels: Vec<[u8; 3]> = if columns {
            (0..HEIGHT).map(|y| pixel(data, line, y)).collect()
        } else {
            (0..WIDTH).map(|x| pixel(data, x, line)).collect()
        };
        pixels.sort();
        pixels
    };
    for (id, columns) in [(21, false), (22, true)] {
        let sorted = render(
            &context,
            serde_json::json!({ "retroPalette": id, "retroDither": 60 }),
        );
        dump(&format!("sort-{id}"), &sorted, size);
        assert_ne!(sorted, plain);
        for line in [3, 77, 200, 390] {
            assert_eq!(
                sorted_line(&sorted, line, columns),
                sorted_line(&plain, line, columns)
            );
        }
    }
}

// Demo pictures of the new effects from a real photo: only runs when RETRO_CHECK_PHOTO names
// a picture file and RETRO_CHECK_DUMP a folder for the results.
#[test]
fn effect_demo_pictures() {
    let (Ok(photo), Ok(_)) = (
        std::env::var("RETRO_CHECK_PHOTO"),
        std::env::var("RETRO_CHECK_DUMP"),
    ) else {
        return;
    };
    let Some(context) = context() else {
        println!("skipped, no GPU adapter");
        return;
    };
    let photo = image::open(photo).expect("demo photo").to_rgb8();
    let size = photo.dimensions();
    let linear = |value: u8| f16::from_f32(value as f32 / 255.0);
    let picture: Vec<f16> = photo
        .pixels()
        .flat_map(|p| [linear(p[0]), linear(p[1]), linear(p[2]), f16::from_f32(1.0)])
        .collect();
    let date = crate::effects::date_stamp::pack(2026, 12, 15) as f32;
    let demos = [
        ("demo-original", serde_json::json!({}), 0.0),
        ("demo-datumsstempel", serde_json::json!({}), date),
        (
            "demo-atkinson-schwarzweiss",
            serde_json::json!({ "retroPalette": 113, "retroResolution": 400, "retroDither": 100 }),
            0.0,
        ),
        (
            "demo-atkinson-game-boy",
            serde_json::json!({ "retroPalette": 101, "retroResolution": 160, "retroDither": 100 }),
            0.0,
        ),
        (
            "demo-atkinson-ega",
            serde_json::json!({ "retroPalette": 109, "retroResolution": 320, "retroDither": 100 }),
            0.0,
        ),
        (
            "demo-geordnet-schwarzweiss",
            serde_json::json!({ "retroPalette": 13, "retroResolution": 400, "retroDither": 100 }),
            0.0,
        ),
        (
            "demo-pixel-sorting-waagerecht",
            serde_json::json!({ "retroPalette": 21, "retroDither": 70 }),
            0.0,
        ),
        (
            "demo-pixel-sorting-senkrecht",
            serde_json::json!({ "retroPalette": 22, "retroDither": 70 }),
            0.0,
        ),
    ];
    for (name, adjustments, date) in demos {
        let data = render_picture(&context, &picture, size, adjustments, date);
        dump(name, &data, size);
    }
}
