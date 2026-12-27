//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl Component for RuntimeProbe {
    fn focus_registration(&self) -> Option<FocusRegistration> {
        Some(FocusRegistration::new(self.primary))
    }

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn layout_props(&self) -> &LayoutProps {
        &self.layout
    }

    fn layout_props_mut(&mut self) -> &mut LayoutProps {
        &mut self.layout
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, 100.0, 100.0)
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn render_content(&mut self, _ctx: &mut UIRenderContext) {}

    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        match event {
            UiEvent::Text(text) if text.text == "capture" => {
                self.event_count += 1;
                ctx.capture_pointer(self.primary);
                ctx.request_focus(self.primary);
                ctx.request_redraw();
                EventPropagation::Stop
            }
            UiEvent::Text(text) if text.text == "release" => {
                self.event_count += 1;
                ctx.release_pointer(self.primary);
                EventPropagation::Stop
            }
            UiEvent::Text(text) if text.text == "overlay" => {
                self.event_count += 1;
                ctx.open_overlay(
                    OverlaySpec::new(self.primary, Rect::new(10.0, 10.0, 40.0, 40.0))
                        .modal(vec![self.primary]),
                );
                EventPropagation::Stop
            }
            UiEvent::Text(text) if text.text == "popover" => {
                self.event_count += 1;
                ctx.open_overlay(OverlaySpec::new(
                    self.primary,
                    Rect::new(20.0, 20.0, 30.0, 30.0),
                ));
                EventPropagation::Stop
            }
            UiEvent::Text(_) => {
                self.event_count += 1;
                EventPropagation::Stop
            }
            UiEvent::Focus(event) => {
                self.focus_events.push(format!("focus:{}", event.target_id));
                ctx.submit_action(ApplicationAction::new("probe.focus"));
                EventPropagation::Continue
            }
            UiEvent::Blur(event) => {
                self.focus_events.push(format!("blur:{}", event.target_id));
                ctx.write_clipboard_text("probe.blur");
                EventPropagation::Continue
            }
            UiEvent::Pointer(pointer) if pointer.event_type == PointerPhase::Down => {
                self.event_count += 1;
                EventPropagation::Continue
            }
            _ => EventPropagation::Continue,
        }
    }
}
