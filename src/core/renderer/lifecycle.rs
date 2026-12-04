//! 原渲染器的lifecycle职责，保持原数据与算法合同。

use super::*;

impl UIRenderContext {
    pub fn clear(&mut self) {
        self.shape_renderer.clear();
        self.text_renderer.clear();
        self.image_renderer.clear();
        self.text_occlusion_rects.clear();
        self.external_shape_break = None;
        self.reset_render_layers();
    }

    /// 标记宿主渲染器应插入的位置，后续形状将作为 Canvas 覆盖层绘制。
    pub(crate) fn mark_external_layer(&mut self) {
        let index_count = self.shape_renderer.indices.len() as u32;
        self.external_shape_break = Some(
            self.external_shape_break
                .map_or(index_count, |existing| existing.min(index_count)),
        );
    }

    pub fn with_rect(&self, rect: Rect) -> Self {
        Self {
            width: self.width,
            height: self.height,
            scale_factor: self.scale_factor,
            rect,
            state: self.state,
            theme: self.theme.clone(),
            shape_renderer: ShapeRenderer::new(),
            // 保留字体纹理和缓存，只清空顶点数据
            text_renderer: TextRenderContext {
                data: TextRenderData::new(),
                font_texture: self.text_renderer.font_texture.clone(),
                font_view: self.text_renderer.font_view.clone(),
                font_sampler: self.text_renderer.font_sampler.clone(),
                glyph_cache: self.text_renderer.glyph_cache.clone(),
                #[cfg(test)]
                test_glyph_cache: self.text_renderer.test_glyph_cache.clone(),
                font_system: self.text_renderer.font_system.clone(),
                device: self.text_renderer.device.clone(),
                queue: self.text_renderer.queue.clone(),
                texture_width: self.text_renderer.texture_width,
                texture_height: self.text_renderer.texture_height,
                next_x: self.text_renderer.next_x,
                next_y: self.text_renderer.next_y,
                line_height: self.text_renderer.line_height,
                atlas_capacity_error: self.text_renderer.atlas_capacity_error.clone(),
            },
            image_renderer: ImageRenderContext {
                data: TextRenderData::new(),
                texture: self.image_renderer.texture.clone(),
                view: self.image_renderer.view.clone(),
                sampler: self.image_renderer.sampler.clone(),
                entries: self.image_renderer.entries.clone(),
                device: self.image_renderer.device.clone(),
                queue: self.image_renderer.queue.clone(),
                width: self.image_renderer.width,
                height: self.image_renderer.height,
                next_x: self.image_renderer.next_x,
                next_y: self.image_renderer.next_y,
                row_height: self.image_renderer.row_height,
            },
            transform_stack: TransformStack::new(),
            clip_stack: Vec::new(),
            text_occlusion_rects: Vec::new(),
            external_shape_break: None,
            render_segments: Vec::new(),
            render_segment_cursor: layers::RenderCursor::default(),
            active_render_layer: RenderLayer::BASE,
            next_render_segment_order: 0,
        }
    }

    pub fn merge_shapes(&mut self, other: &Self) {
        let base = self.shape_renderer.vertices.len() as u32;
        self.shape_renderer
            .vertices
            .extend_from_slice(&other.shape_renderer.vertices);
        self.shape_renderer
            .indices
            .extend(other.shape_renderer.indices.iter().map(|i| i + base));
    }
}
