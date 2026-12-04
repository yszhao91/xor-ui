//! 原所有者的footer职责；复用同一模型和执行合同。
use super::*;

/// Footer 配置
#[derive(Debug, Clone)]
pub struct FooterConfig {
    pub height: f32,
    pub style: FooterStyle,
}

impl Default for FooterConfig {
    fn default() -> Self {
        Self {
            height: 64.0,
            style: FooterStyle::default(),
        }
    }
}

/// Footer 样式
#[derive(Debug, Clone)]
pub struct FooterStyle {
    pub background: [f32; 4],
    pub color: [f32; 4],
    pub padding: f32,
}

impl Default for FooterStyle {
    fn default() -> Self {
        Self {
            background: [0.96, 0.96, 0.96, 1.0], // #f5f5f5
            color: [0.20, 0.25, 0.33, 1.0],
            padding: 50.0,
        }
    }
}

/// Footer 底部布局
#[derive(Debug, Clone)]
pub struct Footer {
    pub config: FooterConfig,
    pub transform: ComponentTransform,
    pub size: (f32, f32),
    pub layout_props: LayoutProps,
}

impl Footer {
    pub fn new(x: f32, y: f32, width: f32) -> Self {
        let config = FooterConfig::default();
        let mut transform = ComponentTransform::default();
        transform.set_position(x, y);
        Self {
            config: config.clone(),
            transform,
            size: (width, config.height),
            layout_props: LayoutProps::default(),
        }
    }
}

impl Component for Footer {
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
