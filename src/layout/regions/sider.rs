//! 原所有者的sider职责；复用同一模型和执行合同。
use super::*;

/// Sider 配置
#[derive(Debug, Clone)]
pub struct SiderConfig {
    pub width: f32,
    pub collapsed_width: f32,
    pub collapsible: bool,
    pub collapsed: bool,
    pub theme: LayoutTheme,
    pub style: SiderStyle,
}

impl Default for SiderConfig {
    fn default() -> Self {
        Self {
            width: 200.0,
            collapsed_width: 80.0,
            collapsible: false,
            collapsed: false,
            theme: LayoutTheme::Dark,
            style: SiderStyle::default(),
        }
    }
}

/// Sider 样式
#[derive(Debug, Clone)]
pub struct SiderStyle {
    pub background: [f32; 4],
    pub trigger_bg: [f32; 4],
    pub trigger_color: [f32; 4],
}

impl Default for SiderStyle {
    fn default() -> Self {
        Self {
            background: [0.0, 0.08, 0.16, 1.0], // #001529
            trigger_bg: [0.0, 0.13, 0.25, 1.0], // #002140
            trigger_color: [1.0, 1.0, 1.0, 1.0],
        }
    }
}

/// Sider 侧边栏
#[derive(Debug, Clone)]
pub struct Sider {
    pub config: SiderConfig,
    pub transform: ComponentTransform,
    pub size: (f32, f32),
    pub layout_props: LayoutProps,
}

impl Sider {
    pub fn new(x: f32, y: f32, height: f32) -> Self {
        let config = SiderConfig::default();
        let mut transform = ComponentTransform::default();
        transform.set_position(x, y);
        Self {
            config: config.clone(),
            transform,
            size: (config.width, height),
            layout_props: LayoutProps::default(),
        }
    }

    pub fn with_collapsible(mut self, collapsible: bool) -> Self {
        self.config.collapsible = collapsible;
        self
    }

    pub fn toggle_collapse(&mut self) {
        if self.config.collapsible {
            self.config.collapsed = !self.config.collapsed;
            self.size.0 = if self.config.collapsed {
                self.config.collapsed_width
            } else {
                self.config.width
            };
        }
    }

    pub fn get_current_width(&self) -> f32 {
        if self.config.collapsed {
            self.config.collapsed_width
        } else {
            self.config.width
        }
    }

    pub(super) fn render_sider(&self, ctx: &mut UIRenderContext) {
        let current_width = self.get_current_width();

        // 绘制背景
        ctx.fill_rounded_rect(
            Rect::new(0.0, 0.0, current_width, self.size.1),
            current_width,
            self.size.1,
            0.0,
            self.config.style.background,
        );

        // 如果可折叠，绘制触发器
        if self.config.collapsible {
            let trigger_height = 48.0;
            let trigger_y = self.size.1 - trigger_height;

            ctx.fill_rounded_rect(
                Rect::new(0.0, trigger_y, current_width, trigger_height),
                current_width,
                trigger_height,
                0.0,
                self.config.style.trigger_bg,
            );
        }
    }

    pub(super) fn toggle_from_event(&mut self, event: &UiEvent) -> bool {
        if !self.config.collapsible {
            return false;
        }

        match event {
            _ if event.is_primary_pointer_event(PointerPhase::Down) => {
                let Some(point) = event.pointer_position() else {
                    return false;
                };
                let current_width = self.get_current_width();
                let trigger_height = 48.0;
                let trigger_y = self.size.1 - trigger_height;

                if point.x >= 0.0
                    && point.x <= current_width
                    && point.y >= trigger_y
                    && point.y <= trigger_y + trigger_height
                {
                    self.toggle_collapse();
                    return true;
                }
            }
            _ => {}
        }
        false
    }
}

impl Component for Sider {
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
        Rect::new(0.0, 0.0, self.get_current_width(), self.size.1)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.render_sider(ctx);
    }

    fn handle_event(&mut self, _ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        if self.toggle_from_event(event) {
            EventPropagation::Stop
        } else {
            EventPropagation::Continue
        }
    }
}
