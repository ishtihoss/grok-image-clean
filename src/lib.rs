//! Standalone Grok Build attachment image normalizer.
//!
//! Library surface for a future PorkiCoder MCP capability: call
//! [`clean_image`] then write the bytes. The CLI is a thin wrapper.

pub mod image_compress;
pub mod normalize;

pub use image_compress::{ReEncodeParams, re_encode_under_limit};
pub use normalize::{
    MAX_ENCODE_PIXELS, MAX_ENCODE_SIDE_PX, MAX_IMAGE_BYTES, NORMALIZE_PARAMS, clean_image,
    extension_for_mime, format_bytes,
};
