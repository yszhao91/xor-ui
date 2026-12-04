//! 原渲染器的context职责，保持原数据与算法合同。

use super::*;

#[derive(Debug)]
pub struct UIRenderContext {
    pub width: u32,
    pub height: u32,
    /// 逻辑像素到物理像素的比例，用于字形栅格与像素对齐。
    pub scale_factor: f32,
    pub rect: Rect,
    pub state: crate::core::interaction::InteractionState,
    pub theme: Theme,
    pub shape_renderer: ShapeRenderer,
    pub text_renderer: TextRenderContext,
    pub image_renderer: ImageRenderContext,
    pub(crate) transform_stack: TransformStack,
    /// 裁剪区域栈（世界坐标）
    pub(crate) clip_stack: Vec<Rect>,
    /// World-space regions occupied by elevated overlays. Normal text drawn
    /// after these regions is skipped so menus/tooltips cover other text.
    pub(crate) text_occlusion_rects: Vec<Rect>,
    /// 外部渲染应插入到形状索引流中的位置。
    pub(crate) external_shape_break: Option<u32>,
    /// 已封口的逻辑渲染片段。后端按 z-index 排序后逐片绘制，
    /// 从而保证每层的背景、图片、文字保持正确遮挡关系。
    pub(super) render_segments: Vec<layers::RenderSegment>,
    pub(super) render_segment_cursor: layers::RenderCursor,
    pub(super) active_render_layer: RenderLayer,
    pub(super) next_render_segment_order: u32,
}

impl UIRenderContext {
    pub fn new(
        width: u32,
        height: u32,
        theme: Theme,
        device: Arc<Device>,
        queue: Arc<Queue>,
    ) -> Result<Self, FontError> {
        Self::new_with_scale_factor(width, height, 1.0, theme, device, queue)
    }

    pub fn new_with_scale_factor(
        width: u32,
        height: u32,
        scale_factor: f32,
        theme: Theme,
        device: Arc<Device>,
        queue: Arc<Queue>,
    ) -> Result<Self, FontError> {
        let font_system = FontSystem::shared()?;
        let scale_factor = normalize_render_scale(scale_factor);

        let texture_width = 2048u32;
        let texture_height = 2048u32;
        let font_texture = device.create_texture(&TextureDescriptor {
            label: Some("Font Texture"),
            size: Extent3d {
                width: texture_width,
                height: texture_height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_DST
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });

        let font_view = font_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let font_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Font Sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });

        let mut text_context = TextRenderContext::new();
        text_context.font_texture = Some(Arc::new(font_texture));
        text_context.font_view = Some(Arc::new(font_view));
        text_context.font_sampler = Some(Arc::new(font_sampler));
        text_context.font_system = Some(font_system);
        text_context.device = Some(Arc::clone(&device));
        text_context.queue = Some(Arc::clone(&queue));
        text_context.texture_width = texture_width;
        text_context.texture_height = texture_height;

        let image_renderer = ImageRenderContext::new(Arc::clone(&device), Arc::clone(&queue));

        Ok(Self {
            width,
            height,
            scale_factor,
            rect: Rect {
                x: 0.0,
                y: 0.0,
                width: width as f32,
                height: height as f32,
            },
            state: crate::core::interaction::InteractionState::Normal,
            theme,
            shape_renderer: ShapeRenderer::new(),
            text_renderer: text_context,
            image_renderer,
            transform_stack: TransformStack::new(),
            clip_stack: Vec::new(),
            text_occlusion_rects: Vec::new(),
            external_shape_break: None,
            render_segments: Vec::new(),
            render_segment_cursor: layers::RenderCursor::default(),
            active_render_layer: RenderLayer::BASE,
            next_render_segment_order: 0,
        })
    }

    pub fn new_headless(width: u32, height: u32, theme: Theme) -> Self {
        Self::new_headless_with_scale_factor(width, height, 1.0, theme)
    }

    pub fn new_headless_with_scale_factor(
        width: u32,
        height: u32,
        scale_factor: f32,
        theme: Theme,
    ) -> Self {
        let mut text_renderer = TextRenderContext::new();
        text_renderer.font_system = FontSystem::shared().ok();
        Self {
            width,
            height,
            scale_factor: normalize_render_scale(scale_factor),
            rect: Rect {
                x: 0.0,
                y: 0.0,
                width: width as f32,
                height: height as f32,
            },
            state: crate::core::interaction::InteractionState::Normal,
            theme,
            shape_renderer: ShapeRenderer::new(),
            text_renderer,
            image_renderer: ImageRenderContext::default(),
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

    /// 更新逻辑视口与 DPI，不重建字体系统、字形图集和图片缓存。
    ///
    /// 宿主应在窗口物理尺寸或缩放比例变化后调用此方法。返回值表示视口是否变化。
    pub fn resize_viewport(&mut self, width: u32, height: u32, scale_factor: f32) -> bool {
        let width = width.max(1);
        let height = height.max(1);
        let scale_factor = normalize_render_scale(scale_factor);
        if self.width == width
            && self.height == height
            && self.scale_factor.to_bits() == scale_factor.to_bits()
        {
            return false;
        }
        self.width = width;
        self.height = height;
        self.scale_factor = scale_factor;
        self.rect = Rect::new(0.0, 0.0, width as f32, height as f32);
        true
    }
}
