//! Attachment ingest path from Grok Build `image_normalize.rs`.
//!
//! Caps and quality ladder are copied from:
//! https://github.com/xai-org/grok-build/blob/main/crates/codegen/xai-grok-shell/src/session/image_normalize.rs
//! Apache-2.0, Copyright 2023-2026 SpaceXAI.

use crate::image_compress::{FilterType, ReEncodeParams, re_encode_under_limit};

/// Decoded attachment bytes above this are re-encoded to fit this cap.
/// Grok's UI prints 1_500_000 as "1.4 MB".
pub const MAX_IMAGE_BYTES: usize = 1_500_000;
pub const MAX_ENCODE_PIXELS: u64 = 2_408_448;
pub const MAX_ENCODE_SIDE_PX: u32 = 2000;
pub const MIN_ENCODE_SIDE_PX: u32 = 512;
pub const JPEG_QUALITY_STEPS: &[u8] = &[88, 80, 72, 64, 56, 48, 40, 32];
const DOWNSCALE_FILTER: FilterType = FilterType::CatmullRom;

pub const NORMALIZE_PARAMS: ReEncodeParams = ReEncodeParams {
    max_bytes: MAX_IMAGE_BYTES,
    max_side_px: MAX_ENCODE_SIDE_PX,
    max_pixels: MAX_ENCODE_PIXELS,
    min_side_px: MIN_ENCODE_SIDE_PX,
    quality_steps: JPEG_QUALITY_STEPS,
    filter: DOWNSCALE_FILTER,
};

#[derive(Debug, Clone)]
pub struct CleanResult {
    pub bytes: Vec<u8>,
    pub mime: &'static str,
    pub original_bytes: usize,
    pub original_width: u32,
    pub original_height: u32,
    pub output_width: u32,
    pub output_height: u32,
    pub passthrough: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum CleanError {
    #[error("decode: {0}")]
    Decode(String),
    #[error("{0}")]
    ReEncode(String),
}

pub fn format_bytes(n: u64) -> String {
    if n >= 1024 * 1024 {
        format!("{:.1} MB", n as f64 / (1024.0 * 1024.0))
    } else if n >= 1024 {
        format!("{:.1} KB", n as f64 / 1024.0)
    } else {
        format!("{n} B")
    }
}

/// `always_reencode`: strip metadata even when the file is already under
/// Grok's ingest caps. Grok itself passthroughs those files.
pub fn clean_image(raw: &[u8], always_reencode: bool) -> Result<CleanResult, CleanError> {
    let original_bytes = raw.len();
    let decoded = image::load_from_memory(raw).map_err(|e| CleanError::Decode(e.to_string()))?;
    let orig_w = decoded.width();
    let orig_h = decoded.height();
    let params = &NORMALIZE_PARAMS;

    let exceeded_size = original_bytes > MAX_IMAGE_BYTES;
    let exceeded_dimensions = params.exceeds_dimension_caps(orig_w, orig_h);

    if !always_reencode && !exceeded_size && !exceeded_dimensions {
        let mime = sniff_mime(raw);
        return Ok(CleanResult {
            bytes: raw.to_vec(),
            mime,
            original_bytes,
            original_width: orig_w,
            original_height: orig_h,
            output_width: orig_w,
            output_height: orig_h,
            passthrough: true,
        });
    }

    let (buf, new_w, new_h, mime) = re_encode_under_limit(&decoded, params)
        .map_err(|e| CleanError::ReEncode(e.to_string()))?;

    if !always_reencode && buf.len() >= original_bytes {
        return Ok(CleanResult {
            bytes: raw.to_vec(),
            mime: sniff_mime(raw),
            original_bytes,
            original_width: orig_w,
            original_height: orig_h,
            output_width: orig_w,
            output_height: orig_h,
            passthrough: true,
        });
    }

    Ok(CleanResult {
        bytes: buf,
        mime,
        original_bytes,
        original_width: orig_w,
        original_height: orig_h,
        output_width: new_w,
        output_height: new_h,
        passthrough: false,
    })
}

fn sniff_mime(raw: &[u8]) -> &'static str {
    match image::guess_format(raw) {
        Ok(image::ImageFormat::Png) => "image/png",
        Ok(image::ImageFormat::Jpeg) => "image/jpeg",
        Ok(image::ImageFormat::WebP) => "image/webp",
        Ok(image::ImageFormat::Gif) => "image/gif",
        _ => "application/octet-stream",
    }
}

pub fn extension_for_mime(mime: &str) -> &'static str {
    match mime {
        "image/png" => "png",
        "image/webp" => "webp",
        _ => "jpg",
    }
}
