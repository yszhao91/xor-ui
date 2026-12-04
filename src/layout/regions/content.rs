//! 原所有者的content职责；复用同一模型和执行合同。
use super::*;

/// Content 配置
#[derive(Debug, Clone, Default)]
pub struct ContentConfig {
    pub style: ContentStyle,
}

/// Content 样式
#[derive(Debug, Clone)]
pub struct ContentStyle {
    pub background: [f32; 4],
    pub padding: f32,
    pub min_height: f32,
}

impl Default for ContentStyle {
    fn default() -> Self {
        Self {
            background: [1.0, 1.0, 1.0, 1.0],
            padding: 24.0,
            min_height: 280.0,
        }
    }
}

/// Content 内容区域
#[derive(Debug, Clone)]
pub struct Content {
    pub config: ContentConfig,
    pub transform: ComponentTransform,
    pub size: (f32, f32),
    pub layout_props: LayoutProps,
}

impl Content {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        let mut transform = ComponentTransform::default();
        transform.set_position(x, y);
        Self {
            config: ContentConfig::default(),
            transform,
            size: (width, height),
            layout_props: LayoutProps::default(),
        }
    }
}

impl Component for Content {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn layout_props(&self) -> &LayoutProps {
        &self.layout_props
    }

    fn layout_props_mut(&mut self) -> &mut LayoutProps {
        &mut self.layout_props
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        ctx.fill_rounded_rect(
            self.local_bounds(),
            self.size.0,
            self.size.1,
            0.0,
            self.config.style.background,
        );
    }
}
