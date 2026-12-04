//! 原所有者的link职责；复用同一模型和执行合同。
use super::*;

/// Link 链接组件
#[derive(Debug, Clone)]
pub struct Link {
    /// 文本内容
    pub text: String,
    /// 链接地址
    pub href: String,
    /// 是否禁用
    pub disabled: bool,
    /// 是否下划线
    pub underline: bool,
    /// 是否悬停状态
    pub hovered: bool,
    /// 位置和大小
    /// 变换
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
}

impl Link {
    /// 创建新的链接
    pub fn new(text: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            href: href.into(),
            disabled: false,
            underline: true,
            hovered: false,
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            size: (100.0, 20.0),
        }
    }

    /// 设置是否禁用
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 设置是否下划线
    pub fn underline(mut self, underline: bool) -> Self {
        self.underline = underline;
        self
    }

    /// 设置位置
    pub fn position(self, _x: f32, _y: f32) -> Self {
        self
    }

    /// 检查点是否在链接内
    pub(super) fn contains_point(&self, point: Point) -> bool {
        point.x >= 0.0 && point.x <= self.size.0 && point.y >= 0.0 && point.y <= self.size.1
    }
}

impl Component for Link {
    impl_component_layout_props!();

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        let theme = current_theme();

        let color = if self.disabled {
            let mut c = theme.colors.text_primary;
            c[3] *= 0.4;
            c
        } else if self.hovered {
            // 悬停时颜色变亮
            let mut c = theme.colors.primary;
            c[0] = (c[0] * 1.2).min(1.0);
            c[1] = (c[1] * 1.2).min(1.0);
            c[2] = (c[2] * 1.2).min(1.0);
            c
        } else {
            theme.colors.primary
        };

        let font_size = 14.0;

        ctx.draw_text(
            &self.text,
            Point::new(0.0, 0.0),
            TextAlign::Left,
            TextBaseline::Top,
            color,
            font_size,
        );

        // 绘制下划线
        if self.underline {
            let text_width = ctx.measure_text(&self.text, font_size);
            ctx.draw_line(
                Point::new(0.0, font_size + 2.0),
                Point::new(text_width, font_size + 2.0),
                1.0,
                color,
            );
        }
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if self.disabled {
            return EventPropagation::Continue;
        }

        match event {
            _ if event.is_pointer_event(PointerPhase::Move) => {
                self.hovered = self
                    .transform
                    .event_point_to_local(event)
                    .is_some_and(|point| self.contains_point(point));
            }
            _ if event.is_pointer_event(PointerPhase::Leave) => {
                self.hovered = false;
            }
            _ if event.is_primary_pointer_event(PointerPhase::Click)
                && self
                    .transform
                    .event_point_to_local(event)
                    .is_some_and(|point| self.contains_point(point)) =>
            {
                // 链接被点击，实际应用中应该触发导航
                println!("Link clicked: {}", self.href);
                return EventPropagation::Stop;
            }
            _ => {}
        }

        EventPropagation::Continue
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }
}
