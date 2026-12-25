//! Loading cached device images into egui textures.

use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use eframe::egui::{ColorImage, Context, TextureHandle, TextureOptions};
use rapoo_core::assets;
use rapoo_core::catalog::Catalog;

/// Device images for the demo device.
#[derive(Default)]
pub struct DeviceTextures {
    /// Home-card thumbnail (`thumb_<color>.png`).
    pub thumb: Option<TextureHandle>,
    /// Device-page image (`func_<color>.png` for mice, frame for keyboards).
    pub func: Option<TextureHandle>,
}

impl DeviceTextures {
    /// Load textures for `model` from the local asset cache.
    pub fn load(ctx: &Context, model: &str) -> Self {
        let catalog = Catalog::global();
        let entry = catalog.find(model);
        let thumb = entry
            .and_then(|entry| assets::thumb_relative(entry, None))
            .and_then(|relative| load_relative(ctx, &relative));
        let func = entry
            .and_then(|entry| assets::device_relative(entry, false))
            .and_then(|relative| load_relative(ctx, &relative));
        Self { thumb, func }
    }
}

fn load_relative(ctx: &Context, relative: &str) -> Option<TextureHandle> {
    let path = assets::find_cached(relative)?;
    let image = decode_png(&path).ok()?;
    Some(ctx.load_texture(format!("asset:{relative}"), image, TextureOptions::LINEAR))
}

fn decode_png(path: &Path) -> Result<ColorImage, String> {
    let file = File::open(path).map_err(|error| error.to_string())?;
    let mut decoder = png::Decoder::new(BufReader::new(file));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|error| error.to_string())?;
    let buffer_size = reader
        .output_buffer_size()
        .ok_or_else(|| "PNG output buffer is too large".to_owned())?;
    let mut buffer = vec![0u8; buffer_size];
    let info = reader
        .next_frame(&mut buffer)
        .map_err(|error| error.to_string())?;
    let bytes = &buffer[..info.buffer_size()];
    let rgba: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => bytes.to_vec(),
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity(bytes.len() / 3 * 4);
            for pixel in bytes.as_chunks::<3>().0 {
                out.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 255]);
            }
            out
        }
        png::ColorType::GrayscaleAlpha => {
            let mut out = Vec::with_capacity(bytes.len() * 2);
            for pixel in bytes.as_chunks::<2>().0 {
                out.extend_from_slice(&[pixel[0], pixel[0], pixel[0], pixel[1]]);
            }
            out
        }
        png::ColorType::Grayscale => {
            let mut out = Vec::with_capacity(bytes.len() * 4);
            for &value in bytes {
                out.extend_from_slice(&[value, value, value, 255]);
            }
            out
        }
        png::ColorType::Indexed => {
            return Err("indexed PNG was not expanded".to_owned());
        }
    };
    let width = info.width as usize;
    let height = info.height as usize;
    if rgba.len() != width * height * 4 {
        return Err("unexpected PNG buffer size".to_owned());
    }
    Ok(ColorImage::from_rgba_unmultiplied([width, height], &rgba))
}
