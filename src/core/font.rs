//! Unified font discovery, fallback, shaping, and glyph rasterization.

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::error::Error;
use std::fmt;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use cosmic_text::{
    Attrs, Buffer, CacheKey, FontSystem as CosmicFontSystem, Metrics, Shaping, SwashCache,
    SwashContent, Wrap, fontdb,
};
use unicode_segmentation::UnicodeSegmentation;

const SHAPE_CACHE_CAPACITY: usize = 1_024;
const RASTER_CACHE_CAPACITY: usize = 4_096;

mod emoji;
mod model;
mod selection;
mod shaping;
pub use model::{FontError, FontTextStyle, GlyphMetrics, ShapedGlyph, ShapedText};
use model::{FontState, ShapeCacheKey};
pub(crate) use model::{GlyphCacheKey, GlyphRasterization};
use shaping::{
    font_paths, normalize_font_size, normalize_scale_factor, shape_text, validate_font_path,
};

/// The single font service used by layout measurement and rendering.
///
/// It owns platform font discovery, application font registration, OpenType
/// shaping, fallback, bidirectional layout, and glyph rasterization. Callers
/// never need to own a platform font or rasterizer handle.
pub struct FontSystem {
    state: RefCell<FontState>,
}

impl fmt::Debug for FontSystem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let state = self.state.borrow();
        formatter
            .debug_struct("FontSystem")
            .field("fonts", &state.paths.len())
            .field("shape_cache_len", &state.shape_cache_len)
            .field("raster_cache_len", &state.raster_cache.image_cache.len())
            .finish()
    }
}

impl FontSystem {
    /// Discovers installed fonts through the platform font database.
    pub fn new() -> Result<Self, FontError> {
        Self::from_cosmic(CosmicFontSystem::new())
    }

    /// 从应用提供的字体字节构造同一整形/栅格服务，适用于浏览器无系统字体的环境。
    /// 字体来源和授权由宿主提供；空/损坏数据不能冒充可用字体。
    pub fn from_font_data(fonts: impl IntoIterator<Item = Vec<u8>>) -> Result<Self, FontError> {
        let mut database = fontdb::Database::new();
        for bytes in fonts {
            database.load_font_data(bytes);
        }
        if database.is_empty() {
            return Err(FontError::NoUsableFont);
        }
        Self::from_cosmic(CosmicFontSystem::new_with_locale_and_db(
            "zh-CN".to_owned(),
            database,
        ))
    }

    /// Discovers installed fonts and registers the supplied application fonts.
    pub fn with_fonts(paths: impl IntoIterator<Item = PathBuf>) -> Result<Self, FontError> {
        let mut system = CosmicFontSystem::new();
        for path in paths {
            validate_font_path(&path)?;
            system
                .db_mut()
                .load_font_file(&path)
                .map_err(|error| FontError::FontDatabase(error.to_string()))?;
        }
        Self::from_cosmic(system)
    }

    fn from_cosmic(mut system: CosmicFontSystem) -> Result<Self, FontError> {
        if system.db().is_empty() {
            return Err(FontError::NoUsableFont);
        }
        // Windows 编辑器/终端沿系统 Consolas；不可用时保留数据库原有等宽回退。
        // 不把 fontdb 的 Courier New 默认值误当成 VS Code 的终端字体选择。
        if cfg!(target_os = "windows")
            && system
                .db()
                .query(&fontdb::Query {
                    families: &[fontdb::Family::Name("Consolas")],
                    ..Default::default()
                })
                .is_some()
        {
            system.db_mut().set_monospace_family("Consolas");
        }
        let paths = font_paths(system.db());
        Ok(Self {
            state: RefCell::new(FontState {
                system,
                raster_cache: SwashCache::new(),
                paths,
                shape_cache: HashMap::new(),
                shape_cache_len: 0,
                shape_cache_order: VecDeque::new(),
            }),
        })
    }

    /// Registers an application font and invalidates shaped/rasterized results.
    pub fn register_font(&self, path: impl Into<PathBuf>) -> Result<(), FontError> {
        let path = path.into();
        validate_font_path(&path)?;

        let mut state = self.state.borrow_mut();
        let previous_face_count = state.system.db().len();
        state
            .system
            .db_mut()
            .load_font_file(&path)
            .map_err(|error| FontError::FontDatabase(error.to_string()))?;
        if state.system.db().len() == previous_face_count {
            return Err(FontError::FontDatabase(format!(
                "font file contains no usable faces: {}",
                path.display()
            )));
        }
        if !state.paths.contains(&path) {
            state.paths.insert(0, path);
        }
        state.shape_cache.clear();
        state.shape_cache_len = 0;
        state.shape_cache_order.clear();
        state.raster_cache.image_cache.clear();
        Ok(())
    }

    pub fn font_paths(&self) -> Vec<PathBuf> {
        self.state.borrow().paths.clone()
    }

    /// Shapes text once and returns the shared immutable result used by both
    /// measurement and rendering. Cache hits do not clone the glyph vector.
    pub fn shape_text(&self, text: &str, font_size: f32) -> Arc<ShapedText> {
        self.shape_text_at_scale(text, font_size, 1.0)
    }

    /// 按逻辑字号排版，并按目标 DPI 比例生成字形栅格键。
    ///
    /// 文本测量结果始终保持逻辑像素；比例只影响字形纹理清晰度与物理像素定位。
    pub fn shape_text_at_scale(
        &self,
        text: &str,
        font_size: f32,
        scale_factor: f32,
    ) -> Arc<ShapedText> {
        self.shape_styled_at_scale(text, font_size, scale_factor, FontTextStyle::default())
    }

    /// 按真实字体样式整形；测量和绘制必须使用同一参数。
    pub fn shape_styled_at_scale(
        &self,
        text: &str,
        font_size: f32,
        scale_factor: f32,
        style: FontTextStyle,
    ) -> Arc<ShapedText> {
        let size = normalize_font_size(font_size);
        let scale_factor = normalize_scale_factor(scale_factor);
        let font_size_bits = size.to_bits();
        let scale_factor_bits = scale_factor.to_bits();
        let bucket = (font_size_bits, scale_factor_bits, style);

        let mut state = self.state.borrow_mut();
        if let Some(shaped) = state
            .shape_cache
            .get(&bucket)
            .and_then(|by_text| by_text.get(text))
        {
            return shaped.clone();
        }

        let shaped = Arc::new(shape_text(
            &mut state.system,
            text,
            size,
            scale_factor,
            style,
        ));
        if state.shape_cache_len >= SHAPE_CACHE_CAPACITY
            && let Some(oldest) = state.shape_cache_order.pop_front()
        {
            let (removed, remove_bucket) = if let Some(by_text) = state.shape_cache.get_mut(&(
                oldest.font_size_bits,
                oldest.scale_factor_bits,
                oldest.style,
            )) {
                let removed = by_text.remove(&oldest.text).is_some();
                (removed, by_text.is_empty())
            } else {
                (false, false)
            };
            if removed {
                state.shape_cache_len -= 1;
            }
            if remove_bucket {
                state.shape_cache.remove(&(
                    oldest.font_size_bits,
                    oldest.scale_factor_bits,
                    oldest.style,
                ));
            }
        }
        let cache_key = ShapeCacheKey {
            text: text.to_owned(),
            font_size_bits,
            scale_factor_bits,
            style,
        };
        state.shape_cache_order.push_back(cache_key.clone());
        state
            .shape_cache
            .entry(bucket)
            .or_default()
            .insert(cache_key.text, shaped.clone());
        state.shape_cache_len += 1;
        shaped
    }

    /// 无GPU图集的测试借原整形收集结果补栅格键，不重算换行或字符位置。
    #[cfg(test)]
    pub(crate) fn collected_shapes_for_test(
        &self,
        font_size: f32,
        scale_factor: f32,
    ) -> Vec<Arc<ShapedText>> {
        let key = (
            normalize_font_size(font_size).to_bits(),
            normalize_scale_factor(scale_factor).to_bits(),
            FontTextStyle::default(),
        );
        self.state
            .borrow()
            .shape_cache
            .get(&key)
            .map_or_else(Vec::new, |texts| texts.values().cloned().collect())
    }

    pub(crate) fn rasterize(&self, glyph: &ShapedGlyph) -> Option<GlyphRasterization> {
        let mut state = self.state.borrow_mut();
        if state.raster_cache.image_cache.len() >= RASTER_CACHE_CAPACITY {
            state.raster_cache.image_cache.clear();
        }
        let state = &mut *state;
        let image = state
            .raster_cache
            .get_image(&mut state.system, glyph.cache_key)
            .clone()?;
        let width = image.placement.width;
        let height = image.placement.height;
        if width == 0 || height == 0 {
            return None;
        }

        let (pixels, is_color) = match image.content {
            SwashContent::Mask => {
                let mut pixels = Vec::with_capacity(image.data.len() * 4);
                for alpha in image.data {
                    pixels.extend_from_slice(&[255, 255, 255, alpha]);
                }
                (pixels, false)
            }
            SwashContent::Color => (image.data, true),
            SwashContent::SubpixelMask => {
                let mut pixels = Vec::with_capacity(image.data.len());
                for channels in image.data.as_chunks::<4>().0 {
                    let alpha = channels[0].max(channels[1]).max(channels[2]);
                    pixels.extend_from_slice(&[255, 255, 255, alpha]);
                }
                (pixels, false)
            }
        };

        Some(GlyphRasterization {
            pixels,
            width,
            height,
            // Cache entries must contain only glyph-local placement. Absolute
            // run positions differ every time the same glyph is drawn and are
            // applied by the renderer from `ShapedGlyph::physical_*`.
            offset_x: image.placement.left,
            offset_y: -image.placement.top,
            is_color,
        })
    }
}

mod shared;

#[cfg(test)]
mod tests;
