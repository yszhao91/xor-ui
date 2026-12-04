//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for Drawer {
    impl_component_layout_props!();

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn reconcile_runtime_state(&mut self, ctx: &mut EventCtx) {
        let panel = self.panel_rect();
        if self.overlay.reconcile(
            ctx,
            &mut self.config.visible,
            self.transform.local_rect_to_world(panel),
            false,
        ) == OverlayTransition::Closed
        {
            self.last_action = DrawerAction::Close;
            self.close_interaction.reset_transient();
        }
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
        if !self.config.visible {
            self.update_cached_rects();
            return;
        }

        ctx.with_render_layer(RenderLayer::MODAL, |ctx| {
            self.update_cached_rects();
            let theme = current_theme();
            let bounds = self.local_bounds();
            let panel = self.panel_rect.unwrap_or_else(|| self.panel_rect());

            if self.config.mask {
                ctx.fill_rounded_rect(
                    bounds,
                    bounds.width,
                    bounds.height,
                    0.0,
                    theme.colors.bg_mask,
                );
            }

            ctx.fill_rounded_rect(
                panel,
                panel.width,
                panel.height,
                PANEL_RADIUS,
                theme.colors.bg_container,
            );
            ctx.stroke_rounded_rect(
                panel,
                PANEL_RADIUS,
                1.0,
                theme.colors.border_secondary,
                None,
            );

            let header = Rect::new(
                panel.x,
                panel.y,
                panel.width,
                HEADER_HEIGHT.min(panel.height),
            );
            ctx.fill_rounded_rect(
                header,
                header.width,
                header.height,
                0.0,
                theme.colors.bg_container,
            );
            ctx.fill_rounded_rect(
                Rect::new(panel.x, panel.y + header.height - 1.0, panel.width, 1.0),
                panel.width,
                1.0,
                0.0,
                theme.colors.border_secondary,
            );

            if !self.config.title.is_empty() {
                ctx.draw_text_overlay(
                    &self.config.title,
                    Point::new(panel.x + 20.0, panel.y + header.height / 2.0),
                    TextAlign::Left,
                    TextBaseline::Middle,
                    theme.colors.text_primary,
                    16.0,
                );
            }

            if self.config.closable {
                let close_rect = self
                    .close_rect
                    .unwrap_or_else(|| self.close_rect_for_panel(panel));
                if self.close_interaction.hovered || self.close_interaction.pressed {
                    let close_bg = if self.close_interaction.pressed {
                        theme.colors.component_active
                    } else {
                        theme.colors.component_hover
                    };
                    ctx.fill_rounded_rect(
                        close_rect,
                        close_rect.width,
                        close_rect.height,
                        6.0,
                        close_bg,
                    );
                }
                let icon_color = if self.close_interaction.hovered {
                    theme.colors.text_primary
                } else {
                    theme.colors.text_secondary
                };
                let icon_pos = Point::new(
                    close_rect.x + (close_rect.width - CLOSE_SIZE) / 2.0,
                    close_rect.y + (close_rect.height - CLOSE_SIZE) / 2.0,
                );
                let _ =
                    ctx.draw_semantic_icon(SemanticIcon::Close, icon_pos, CLOSE_SIZE, icon_color);
            }

            if let Some(content) = &self.config.content {
                let content_top = panel.y + header.height + 20.0;
                ctx.draw_text_overlay(
                    content,
                    Point::new(panel.x + 20.0, content_top),
                    TextAlign::Left,
                    TextBaseline::Top,
                    theme.colors.text_secondary,
                    14.0,
                );
            } else {
                let body = Rect::new(
                    panel.x + 20.0,
                    panel.y + header.height + 24.0,
                    (panel.width - 40.0).max(0.0),
                    76.0_f32.min((panel.height - header.height - 48.0).max(0.0)),
                );
                for (index, ratio) in [0.86, 0.68, 0.48].iter().enumerate() {
                    let line_width = body.width * ratio;
                    let y = body.y + index as f32 * 24.0;
                    ctx.fill_rounded_rect(
                        Rect::new(body.x, y, line_width, 10.0),
                        line_width,
                        10.0,
                        4.0,
                        theme.colors.component,
                    );
                }
            }
        });
    }

    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        if self.overlay.synchronize(ctx, &mut self.config.visible) == OverlayTransition::Closed {
            self.last_action = DrawerAction::Close;
            self.close_interaction.reset_transient();
            return EventPropagation::Stop;
        }
        if !self.config.visible {
            return EventPropagation::Continue;
        }

        self.update_cached_rects();

        match event {
            _ if event.is_pointer_event(PointerPhase::Move) => {
                if let Some(point) = self.event_point(event) {
                    let close_inside = self.close_rect.is_some_and(|rect| rect.contains(point));
                    self.close_interaction.pointer_move(close_inside);
                    if self.panel_rect.is_some_and(|rect| rect.contains(point)) {
                        return EventPropagation::Stop;
                    }
                }
                EventPropagation::Continue
            }
            _ if event.is_pointer_event(PointerPhase::Leave) => {
                self.close_interaction.reset_transient();
                EventPropagation::Continue
            }
            _ if event.is_primary_pointer_event(PointerPhase::Down) => {
                if let Some(point) = self.event_point(event) {
                    let close_inside = self.close_rect.is_some_and(|rect| rect.contains(point));
                    if matches!(
                        self.close_interaction.pointer_down(close_inside),
                        ControlEventOutcome::Pressed
                    ) {
                        return EventPropagation::Stop;
                    }
                    if self.panel_rect.is_some_and(|rect| rect.contains(point)) {
                        return EventPropagation::Stop;
                    }
                }
                EventPropagation::Continue
            }
            _ if event.is_primary_pointer_event(PointerPhase::Up) => {
                if let Some(point) = self.event_point(event) {
                    let close_inside = self.close_rect.is_some_and(|rect| rect.contains(point));
                    if matches!(
                        self.close_interaction.pointer_up(close_inside),
                        ControlEventOutcome::Clicked
                    ) {
                        self.close_runtime(ctx);
                        return EventPropagation::Stop;
                    }
                    if self.panel_rect.is_some_and(|rect| rect.contains(point)) {
                        return EventPropagation::Stop;
                    }
                }
                EventPropagation::Continue
            }
            _ if event.is_primary_pointer_event(PointerPhase::Click) => {
                if let Some(point) = self.event_point(event) {
                    let close_inside = self.close_rect.is_some_and(|rect| rect.contains(point));
                    if close_inside && self.config.closable {
                        self.close_runtime(ctx);
                        return EventPropagation::Stop;
                    }

                    let panel_inside = self.panel_rect.is_some_and(|rect| rect.contains(point));
                    if panel_inside {
                        return EventPropagation::Stop;
                    }
                }
                EventPropagation::Continue
            }
            _ => EventPropagation::Continue,
        }
    }
}
