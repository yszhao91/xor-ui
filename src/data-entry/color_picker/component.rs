//! 原颜色组件生命周期及绘制入口。
use super::*;
impl Component for ColorPicker {
    impl_component_layout_props!();

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn reconcile_runtime_state(&mut self, ctx: &mut EventCtx) {
        let bounds = self.overlay_bounds();
        let disabled = self.config.disabled;
        if self
            .overlay
            .reconcile(ctx, &mut self.is_open, bounds, disabled)
            == OverlayTransition::Closed
        {
            self.clear_popup_transients();
            self.state = ColorPickerState::Normal;
            self.result.get_or_insert(ColorPickerResult::Cancelled);
            self.restore_original_color();
            self.drag = None;
            ctx.release_pointer(self.overlay.owner());
        }
        // 模态输入只交给本组件；已有输入子控件的拖动捕获保持原所有权。
        if self.is_open && ctx.captured_pointer().is_none() {
            ctx.capture_pointer(self.overlay.owner());
        }
    }

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn pointer_capture_registration(&self) -> Option<crate::ComponentId> {
        Some(self.overlay.owner())
    }
    fn focus_registration(&self) -> Option<crate::FocusRegistration> {
        (!self.config.disabled).then_some(crate::FocusRegistration::new(self.overlay.owner()))
    }
    fn cancel_pointer_interaction(&mut self, ctx: &mut EventCtx) {
        self.drag = None;
        ctx.release_pointer(self.overlay.owner());
    }
    fn visit_children_mut(&mut self, visitor: &mut dyn FnMut(&mut dyn Component)) {
        if self.is_open {
            for (i, input) in self.fields.iter_mut().enumerate() {
                if i != 4 || self.config.show_alpha {
                    visitor(input);
                }
            }
        }
    }
    fn update_transform(&mut self, parent: &Transform2D) -> bool {
        let changed = self.transform.update_world_transform(parent);
        self.layout_fields();
        changed
    }
    fn handle_captured_descendant_event(
        &mut self,
        ctx: &mut EventCtx,
        target: crate::ComponentId,
        event: &UiEvent,
        propagation: EventPropagation,
    ) -> EventPropagation {
        for i in 0..5 {
            if self.fields[i]
                .focus_registration()
                .is_some_and(|r| r.id == target)
                && matches!(
                    event,
                    UiEvent::Text(_)
                        | UiEvent::Clipboard(_)
                        | UiEvent::Ime(_)
                        | UiEvent::Keyboard(_)
                )
            {
                self.accept_field(i, ctx);
                break;
            }
        }
        if event.is_key_down(KeyCode::Enter) {
            self.finish(ctx, true);
        }
        propagation
    }

    fn local_bounds(&self) -> Rect {
        self.control_bounds()
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        self.set_popup_viewport(ctx.width as f32, ctx.height as f32);
        self.layout_fields();
        let theme = current_theme();
        if self.config.disabled {
            self.state = ColorPickerState::Disabled;
            self.is_open = false;
        }

        let control = self.control_bounds();
        let bg = if self.config.disabled {
            theme.colors.bg_elevated
        } else {
            theme.colors.bg_container
        };
        let border = match self.state {
            ColorPickerState::Focus => theme.colors.primary,
            ColorPickerState::Hover => theme.colors.primary_hover,
            ColorPickerState::Disabled => theme.colors.border_disabled,
            ColorPickerState::Normal => theme.colors.border,
        };

        ctx.fill_rounded_rect(control, control.width, control.height, 6.0, bg);
        ctx.stroke_rounded_rect(control, 6.0, 1.0, border, None);

        if matches!(self.state, ColorPickerState::Focus) && !self.config.disabled {
            ctx.stroke_rounded_rect(
                Rect::new(-2.0, -2.0, control.width + 4.0, control.height + 4.0),
                8.0,
                2.0,
                theme.colors.primary_outline,
                None,
            );
        }

        ctx.push_clip(control);
        let swatch = Rect::new(
            8.0,
            (control.height - PREVIEW_SIZE) / 2.0,
            PREVIEW_SIZE,
            PREVIEW_SIZE,
        );
        self.render_color_swatch(ctx, swatch, self.config.color);
        ctx.stroke_rounded_rect(swatch, 4.0, 1.0, theme.colors.border_secondary, None);

        let fitted = crate::core::text_fit::fit_text(
            ctx,
            &self.display_value(),
            (control.width - swatch.right() - ICON_SIZE - 28.0).max(0.0),
            13.0,
        );
        ctx.draw_text(
            &fitted,
            Point::new(swatch.right() + 8.0, control.height / 2.0),
            TextAlign::Left,
            TextBaseline::Middle,
            if self.config.disabled {
                theme.colors.text_disabled
            } else {
                theme.colors.text_primary
            },
            13.0,
        );

        let icon = if self.is_open {
            SemanticIcon::ChevronUp
        } else {
            SemanticIcon::ChevronDown
        };
        let _ = ctx.draw_semantic_icon(
            icon,
            Point::new(
                control.right() - ICON_SIZE - 10.0,
                (control.height - ICON_SIZE) / 2.0,
            ),
            ICON_SIZE,
            if self.config.disabled {
                theme.colors.text_disabled
            } else {
                theme.colors.text_secondary
            },
        );

        ctx.pop_clip();
        if self.is_open {
            ctx.with_elevated_render_layer(RenderLayer::MODAL.z_index(), |ctx| {
                ctx.with_popup_clip(|ctx| self.render_popup(ctx));
            });
        }
    }

    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        self.handle_picker_event(ctx, event)
    }
}
