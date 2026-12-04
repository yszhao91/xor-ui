//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for Skeleton {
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
        let bounds = self.local_bounds();

        ctx.fill_rounded_rect(
            bounds,
            bounds.width,
            bounds.height,
            6.0,
            theme.colors.bg_container,
        );
        ctx.stroke_rounded_rect(bounds, 6.0, 1.0, theme.colors.border_secondary, None);

        let mut content_x = PADDING;
        let mut content_width = (bounds.width - PADDING * 2.0).max(0.0);
        let mut content_y = PADDING;

        if self.config.avatar {
            let avatar_size = skeleton_avatar_size(Size::Large);
            self.render_placeholder(
                ctx,
                Rect::new(content_x, content_y, avatar_size, avatar_size),
                avatar_size / 2.0,
            );
            content_x += avatar_size + AVATAR_GAP;
            content_width = (content_width - avatar_size - AVATAR_GAP).max(0.0);
        }

        if self.config.title {
            let title_width = (content_width * 0.42).max(56.0).min(content_width);
            self.render_placeholder(
                ctx,
                Rect::new(content_x, content_y + 2.0, title_width, TITLE_HEIGHT),
                4.0,
            );
            content_y += TITLE_HEIGHT + 18.0;
        }

        if self.config.paragraph {
            for row in 0..self.config.paragraph_rows {
                let ratio = if row + 1 == self.config.paragraph_rows {
                    0.62
                } else {
                    0.94
                };
                let row_width = (content_width * ratio).max(32.0).min(content_width);
                self.render_placeholder(
                    ctx,
                    Rect::new(
                        content_x,
                        content_y + row as f32 * (LINE_HEIGHT + LINE_GAP),
                        row_width,
                        LINE_HEIGHT,
                    ),
                    4.0,
                );
            }
        }
    }

    fn handle_event(
        &mut self,
        _ctx: &mut crate::core::EventCtx,
        _event: &UiEvent,
    ) -> EventPropagation {
        EventPropagation::Continue
    }
}
