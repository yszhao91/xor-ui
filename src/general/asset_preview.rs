//! 共用资源预览：只接收已解码像素或类型，目录、字段和详情使用同一比例与裁切。
use crate::{
    AssetPreview, AssetType, Component, ComponentTransform, LayoutProps, Point, Rect,
    UIRenderContext, impl_component_layout_props,
};

/// 无文件读取或资源加载职责的展示组件；没有像素时显示真实类型图标。
#[derive(Debug, Clone)]
pub struct AssetPreviewView {
    transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub preview: Option<AssetPreview>,
    pub kind: AssetType,
    pub size: (f32, f32),
    pub checkerboard: bool,
    pub fallback_icon_size: f32,
}
impl AssetPreviewView {
    /// 图像来源和资源类型由宿主提供，组件只管展示。
    pub fn new(kind: AssetType, preview: Option<AssetPreview>) -> Self {
        Self {
            transform: Default::default(),
            layout_props: Default::default(),
            preview,
            kind,
            size: (128.0, 128.0),
            checkerboard: false,
            fallback_icon_size: 20.0,
        }
    }
    /// 配置父组件中的局部位置。
    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }
    /// 配置预览边界，保持原图长宽比。
    pub fn size(mut self, w: f32, h: f32) -> Self {
        self.size = (w.max(1.0), h.max(1.0));
        self
    }
    /// 为透明纹理显示底色棋盘。
    pub fn checkerboard(mut self, enabled: bool) -> Self {
        self.checkerboard = enabled;
        self
    }
    fn image_rect(&self, p: &AssetPreview) -> Rect {
        let factor = (self.size.0 / p.width as f32).min(self.size.1 / p.height as f32);
        let w = p.width as f32 * factor;
        let h = p.height as f32 * factor;
        Rect::new((self.size.0 - w) * 0.5, (self.size.1 - h) * 0.5, w, h)
    }
}
impl Component for AssetPreviewView {
    impl_component_layout_props!();
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }
    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }
    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }
    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        let bounds = self.local_bounds();
        ctx.push_clip(bounds);
        let mut rendered = false;
        if let Some(p) = self
            .preview
            .as_ref()
            .filter(|p| p.width > 0 && p.height > 0)
            && let Some(handle) = ctx.register_image(&p.rgba8, p.width, p.height)
        {
            let rect = self.image_rect(p);
            if self.checkerboard {
                for row in 0..(rect.height / 8.0).ceil() as usize {
                    for col in 0..(rect.width / 8.0).ceil() as usize {
                        let r = Rect::new(
                            rect.x + col as f32 * 8.0,
                            rect.y + row as f32 * 8.0,
                            8.0_f32.min(rect.width - col as f32 * 8.0),
                            8.0_f32.min(rect.height - row as f32 * 8.0),
                        );
                        ctx.fill_rounded_rect(
                            r,
                            r.width,
                            r.height,
                            0.0,
                            if (row + col) % 2 == 0 {
                                ctx.theme.colors.bg_container
                            } else {
                                ctx.theme.colors.component
                            },
                        );
                    }
                }
            }
            rendered = ctx.draw_image(handle, rect, [1.0; 4]);
        }
        if !rendered {
            let size = self.fallback_icon_size.min(bounds.width).min(bounds.height);
            let _ = ctx.draw_semantic_icon(
                self.kind.icon(),
                Point::new((bounds.width - size) * 0.5, (bounds.height - size) * 0.5),
                size,
                self.kind.color(),
            );
        }
        ctx.pop_clip();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resource_preview_preserves_non_square_image_aspect() {
        let p = AssetPreview::new(vec![255; 8 * 4 * 4].into(), 8, 4).unwrap();
        let view = AssetPreviewView::new(AssetType::Image, Some(p.clone())).size(184.0, 184.0);
        let r = view.image_rect(&p);
        assert_eq!(r, Rect::new(0.0, 46.0, 184.0, 92.0));
    }
}
