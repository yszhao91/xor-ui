//! 字体结果及缓存身份模型，沿原FontSystem单一所有者。
use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FontError {
    NoUsableFont,
    InvalidPath(PathBuf),
    FontDatabase(String),
}

impl fmt::Display for FontError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoUsableFont => formatter.write_str("no usable system or application font found"),
            Self::InvalidPath(path) => write!(formatter, "invalid font path: {}", path.display()),
            Self::FontDatabase(error) => formatter.write_str(error),
        }
    }
}

impl Error for FontError {}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlyphMetrics {
    pub advance: f32,
    pub width: f32,
    pub height: f32,
    pub bearing_x: f32,
    pub bearing_y: f32,
}

/// A glyph after OpenType shaping and bidirectional layout.
///
/// `source_range` is a UTF-8 byte range into the original text. Several source
/// characters can map to one glyph (ligatures), and one source cluster can map
/// to several glyphs (combining scripts).
#[derive(Debug, Clone, PartialEq)]
pub struct ShapedGlyph {
    pub glyph_id: u16,
    pub source_range: Range<usize>,
    pub grapheme_index: usize,
    pub line_index: usize,
    pub x: f32,
    pub y: f32,
    pub rtl: bool,
    pub metrics: GlyphMetrics,
    pub(crate) cache_key: GlyphCacheKey,
    pub(crate) physical_x: i32,
    pub(crate) physical_y: i32,
    pub(crate) raster_scale: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ShapedText {
    pub glyphs: Vec<ShapedGlyph>,
    pub width: f32,
    pub height: f32,
    pub line_height: f32,
    pub has_rtl: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct ShapeCacheKey {
    pub(super) text: String,
    pub(super) font_size_bits: u32,
    pub(super) scale_factor_bits: u32,
    pub(super) style: FontTextStyle,
}

pub(crate) type GlyphCacheKey = CacheKey;

pub(crate) struct GlyphRasterization {
    pub pixels: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub offset_x: i32,
    pub offset_y: i32,
    pub is_color: bool,
}

pub(super) struct FontState {
    pub(super) system: CosmicFontSystem,
    pub(super) raster_cache: SwashCache,
    pub(super) paths: Vec<PathBuf>,
    pub(super) shape_cache: HashMap<(u32, u32, FontTextStyle), HashMap<String, Arc<ShapedText>>>,
    pub(super) shape_cache_len: usize,
    pub(super) shape_cache_order: VecDeque<ShapeCacheKey>,
}

/// 同一字体所有者的真实字重/斜体/等宽整形样式，参与缓存身份。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FontTextStyle {
    pub bold: bool,
    pub italic: bool,
    pub monospace: bool,
    pub serif: bool,
    pub weight: u16,
}
impl Default for FontTextStyle {
    fn default() -> Self {
        Self {
            bold: false,
            italic: false,
            monospace: false,
            serif: false,
            weight: 400,
        }
    }
}
impl FontTextStyle {
    /// 兑现共用CSS样式字段；System/SansSerif沿系统默认无衬线回退。
    pub fn from_css(
        family: Option<crate::core::CssFontFamily>,
        weight: Option<crate::core::FontWeight>,
    ) -> Self {
        Self {
            monospace: matches!(family, Some(crate::core::CssFontFamily::Monospace)),
            serif: matches!(family, Some(crate::core::CssFontFamily::Serif)),
            weight: weight.map_or(400, |weight| weight.value() as u16),
            ..Self::default()
        }
    }
}
