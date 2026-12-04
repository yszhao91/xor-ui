//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for Message {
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
        let theme = current_theme();

        // 计算尺寸
        let icon_size = 14.0;
        let icon_gap = 8.0;
        let padding_x = 12.0;
        let font_size = 14.0;

        let (total_width, total_height) = self.measure(ctx);

        // 更新尺寸
        self.size = (total_width, total_height);

        // 应用动画效果
        let opacity = match self.state {
            MessageState::Entering => self.animation_progress,
            MessageState::Visible => 1.0,
            MessageState::Exiting => 1.0 - self.animation_progress,
            MessageState::Closed => return,
        };

        // 使用本地坐标 (0, 0)
        let local_bounds = Rect::new(0.0, 0.0, total_width, total_height);

        // 绘制背景（白色 + 阴影）
        let mut bg_color = theme.colors.bg_elevated;
        bg_color[3] *= opacity;
        ctx.fill_rounded_rect(local_bounds, total_width, total_height, 8.0, bg_color);

        // 绘制图标
        let icon_color_base = match self.config.semantic_type {
            SemanticType::Success => [0.325, 0.788, 0.471, 1.0], // #52c978
            SemanticType::Info => [0.086, 0.467, 1.0, 1.0],      // #1677ff
            SemanticType::Warning => [0.980, 0.710, 0.094, 1.0], // #fab518
            SemanticType::Error => [1.0, 0.149, 0.020, 1.0],     // #ff2605
            _ => [0.086, 0.467, 1.0, 1.0],
        };
        let mut icon_color = icon_color_base;
        icon_color[3] *= opacity;

        let icon_x = padding_x;
        let icon_y = total_height / 2.0;

        draw_message_icon(
            ctx,
            self.config.icon.as_deref(),
            message_semantic_icon(self.config.semantic_type, self.config.loading),
            icon_x,
            icon_y,
            icon_size,
            icon_color,
        );

        // 绘制文本
        let mut text_color = theme.colors.text_primary;
        text_color[3] *= opacity;

        let text_x = icon_x + icon_size + icon_gap;
        let text_y = total_height / 2.0;

        ctx.draw_text(
            &self.config.content,
            Point {
                x: text_x,
                y: text_y,
            },
            TextAlign::Left,
            TextBaseline::Middle,
            text_color,
            font_size,
        );
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        match event {
            _ if event.is_pointer_event(PointerPhase::Enter) => {
                self.hovered = true;
                if self.config.pause_on_hover && self.paused_at.is_none() {
                    self.paused_at = Some(Instant::now());
                }
                EventPropagation::Stop
            }
            _ if event.is_pointer_event(PointerPhase::Leave) => {
                self.hovered = false;
                if let Some(paused_at) = self.paused_at.take() {
                    self.paused_duration += paused_at.elapsed();
                }
                EventPropagation::Stop
            }
            _ => EventPropagation::Continue,
        }
    }
}
