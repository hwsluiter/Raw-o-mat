// Raw-o-mat: renders a picture through the real pipeline once per recipe file, so the
// recipes of the folder "rezeptbuch" can be looked at without the app. Does nothing
// unless RECIPE_CHECK_DIR (merged adjustment files, *.json) and RECIPE_CHECK_IMAGE are set.
// One <name>.png is written next to every <name>.json. Skipped without a GPU adapter.
use crate::adjustments::lut_processing::parse_lut_file;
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
        label: Some("Recipe Check Device"),
        required_features,
        required_limits: limits.clone(),
        experimental_features: wgpu::ExperimentalFeatures::default(),
        memory_hints: wgpu::MemoryHints::Performance,
        trace: wgpu::Trace::Off,
        default_queue: wgpu::QueueDescriptor::default(),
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

fn to_linear(value: u8) -> f32 {
    let v = value as f32 / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn render(
    context: &GpuContext,
    picture: &image::RgbImage,
    adjustments: &serde_json::Value,
) -> Vec<u8> {
    let (width, height) = picture.dimensions();
    let mut data = Vec::with_capacity((width * height * 4) as usize);
    for pixel in picture.pixels() {
        for channel in pixel.0 {
            data.push(f16::from_f32(to_linear(channel)));
        }
        data.push(f16::from_f32(1.0));
    }
    let texture = context.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Recipe Check Source"),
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
        noise_key: 0,
        scale: 1.0,
    };
    let lut = adjustments["lutPath"]
        .as_str()
        .map(|path| Arc::new(parse_lut_file(path).expect("lut file")));
    let request = RenderRequest {
        adjustments: get_all_adjustments_from_json(
            adjustments,
            false,
            AsShot::reference(),
            RenderOptions::default(),
        ),
        mask_bitmaps: &[],
        mask_cache_key: None,
        lut,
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

#[test]
fn recipes_render() {
    let (Ok(dir), Ok(image_path)) = (
        std::env::var("RECIPE_CHECK_DIR"),
        std::env::var("RECIPE_CHECK_IMAGE"),
    ) else {
        return;
    };
    let Some(context) = context() else {
        eprintln!("recipe check skipped: no GPU adapter");
        return;
    };
    let picture = image::open(&image_path).expect("test picture").to_rgb8();
    let (width, height) = picture.dimensions();
    let mut count = 0;
    for entry in std::fs::read_dir(&dir).expect("recipe folder") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("recipe file");
        let adjustments: serde_json::Value =
            serde_json::from_str(text.trim_start_matches('\u{feff}')).expect("recipe json");
        let data = render(&context, &picture, &adjustments);
        image::RgbaImage::from_raw(width, height, data)
            .expect("image")
            .save(path.with_extension("png"))
            .expect("write png");
        count += 1;
    }
    eprintln!("recipe check: rendered {count} files");
}
