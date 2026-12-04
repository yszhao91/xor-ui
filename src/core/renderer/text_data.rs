//! 原渲染器的text data职责，保持原数据与算法合同。

use super::*;

#[derive(Debug, Clone, Default)]
pub struct TextRenderData {
    pub vertices: Vec<TextVertex>,
    pub indices: Vec<u32>,
}

#[derive(Debug, Clone)]
pub struct GlyphInfo {
    pub uv: [f32; 4],
    pub offset_x: f32,
    pub offset_y: f32,
    pub width: f32,
    pub height: f32,
    pub is_color: bool,
}

pub(super) struct GlyphUpload<'a> {
    pub(super) key: GlyphCacheKey,
    pub(super) pixels: &'a [u8],
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) offset_x: i32,
    pub(super) offset_y: i32,
    pub(super) is_color: bool,
}

#[derive(Clone, Copy)]
pub struct TextPaint {
    /// 水平锚点对齐。
    pub align: crate::core::theme::TextAlign,
    /// 字形可见墨迹的垂直基线。
    pub baseline: crate::core::theme::TextBaseline,
    /// 调用方主题提供的RGBA颜色。
    pub color: [f32; 4],
    /// 逻辑像素字号，DPI由同一渲染器处理。
    pub font_size: f32,
    /// 真实字重、斜体和等宽整形样式。
    pub style: crate::core::font::FontTextStyle,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Debug)]
pub struct TextVertex {
    pub position: [f32; 2],
    pub color: [f32; 4],
    pub uv: [f32; 2],
    pub content: f32,
}

impl Default for TextVertex {
    fn default() -> Self {
        Self {
            position: [0.0, 0.0],
            color: [0.0, 0.0, 0.0, 0.0],
            uv: [0.0, 0.0],
            content: 0.0,
        }
    }
}

impl TextRenderData {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.vertices.clear();
        self.indices.clear();
    }

    pub(super) fn occlude_rect(&mut self, rect: Rect) {
        if self.vertices.is_empty() {
            return;
        }

        let mut kept_vertices = Vec::with_capacity(self.vertices.len());
        let mut kept_indices = Vec::with_capacity(self.indices.len());

        for quad in self.vertices.as_chunks::<4>().0 {
            let glyph_rect = text_quad_bounds(quad);
            if rects_overlap(rect, glyph_rect) {
                continue;
            }

            let base = kept_vertices.len() as u32;
            kept_vertices.extend_from_slice(quad);
            kept_indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }

        self.vertices = kept_vertices;
        self.indices = kept_indices;
    }
}

pub struct TextRenderContext {
    pub data: TextRenderData,
    pub font_texture: Option<Arc<wgpu::Texture>>,
    pub font_view: Option<Arc<wgpu::TextureView>>,
    pub font_sampler: Option<Arc<wgpu::Sampler>>,
    pub(crate) glyph_cache: HashMap<GlyphCacheKey, GlyphInfo>,
    #[cfg(test)]
    pub(super) test_glyph_cache: HashMap<char, GlyphInfo>,
    pub font_system: Option<Rc<FontSystem>>,
    pub device: Option<Arc<Device>>,
    pub queue: Option<Arc<Queue>>,
    pub texture_width: u32,
    pub texture_height: u32,
    pub next_x: u32,
    pub next_y: u32,
    pub line_height: u32,
    pub(super) atlas_capacity_error: Option<String>,
}

impl std::fmt::Debug for TextRenderContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextRenderContext")
            .field("data", &self.data)
            .field(
                "glyph_cache",
                &format!("HashMap with {} entries", self.glyph_cache.len()),
            )
            .field("texture_width", &self.texture_width)
            .field("texture_height", &self.texture_height)
            .finish()
    }
}

impl Default for TextRenderContext {
    fn default() -> Self {
        Self {
            data: TextRenderData::new(),
            font_texture: None,
            font_view: None,
            font_sampler: None,
            glyph_cache: HashMap::new(),
            #[cfg(test)]
            test_glyph_cache: HashMap::new(),
            font_system: None,
            device: None,
            queue: None,
            texture_width: 2048,
            texture_height: 2048,
            next_x: 0,
            next_y: 0,
            line_height: 0,
            atlas_capacity_error: None,
        }
    }
}

impl TextRenderContext {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.data.clear();
    }

    pub(super) fn glyph(&self, shaped: &ShapedGlyph, text: &str) -> Option<&GlyphInfo> {
        if let Some(glyph) = self.glyph_cache.get(&shaped.cache_key) {
            return Some(glyph);
        }
        self.test_glyph(shaped, text)
    }

    #[cfg(test)]
    fn test_glyph(&self, shaped: &ShapedGlyph, text: &str) -> Option<&GlyphInfo> {
        text.get(shaped.source_range.clone())
            .and_then(|source| source.chars().next())
            .and_then(|character| self.test_glyph_cache.get(&character))
    }

    #[cfg(not(test))]
    fn test_glyph(&self, _shaped: &ShapedGlyph, _text: &str) -> Option<&GlyphInfo> {
        None
    }

    #[cfg(test)]
    pub(crate) fn insert_test_glyph(&mut self, character: char, glyph: GlyphInfo) {
        self.test_glyph_cache.insert(character, glyph);
    }
}
