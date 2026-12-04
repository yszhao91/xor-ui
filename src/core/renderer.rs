//! UI渲染器统一导出与职责装配，全部数据与算法位于原所有者叶模块。

use crate::core::font::{FontError, FontSystem, GlyphCacheKey, ShapedGlyph};
use crate::core::texture_upload;
use crate::core::theme::Theme;
use crate::core::transform::{Transform2D, TransformStack};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;
use std::sync::Arc;
use wgpu::{Device, Extent3d, Queue, TextureDescriptor, TextureFormat};

mod atlas;
mod context;
mod dashed_stroke;
mod drawing;
mod geometry;
mod icons;
mod image;
mod layers;
mod lifecycle;
mod rounded_fill;
mod rounded_stroke;
mod scissor;
mod shape;
mod shape_buffers;
mod shape_primitives;
mod text;
mod text_data;
mod transform_clip;

pub use context::UIRenderContext;
pub(crate) use geometry::fallback_text_advance;
pub use geometry::{Point, Rect};
use geometry::{
    normalize_render_scale, points_bounds, rects_overlap, snap_to_physical_pixel, text_quad_bounds,
};
pub use image::{IconHandle, ImageHandle, ImageRenderContext};
pub use layers::RenderLayer;
pub(crate) use layers::RenderSegment;
pub use shape::{DebugFillRect, ShapeRenderer, ShapeVertex};
use text_data::GlyphUpload;
pub use text_data::{GlyphInfo, TextPaint, TextRenderContext, TextRenderData, TextVertex};

#[cfg(test)]
mod shape_tests;
#[cfg(test)]
mod text_model_tests;
#[cfg(test)]
#[path = "renderer/visual_capture/mod.rs"]
mod visual_capture;
#[cfg(test)]
pub(crate) use visual_capture::capture_test_pixels;

#[cfg(any(test, feature = "visual-test-support"))]
#[doc(hidden)]
pub mod visual_test_support;
