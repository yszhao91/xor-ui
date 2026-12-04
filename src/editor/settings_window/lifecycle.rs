//! 设置窗口原Component生命周期；正文选择统一派发到Inspector。
use super::*;

impl Component for EditorSettingsWindow {
    impl_component_layout_props!();

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn update_transform(&mut self, parent: &Transform2D) -> bool {
        let changed = self.transform.update_world_transform(parent);
        if changed {
            self.configure_inspector();
        }
        changed
    }

    /// 原Runtime递归清理子树；本窗口只撤回自身导航提示，不重投子控件事件。
    fn clear_hover_state(&mut self, ctx: &mut EventCtx) {
        if self.chrome.hovered.take().is_some() {
            ctx.request_redraw();
        }
    }

    fn visit_children_mut(&mut self, visitor: &mut dyn FnMut(&mut dyn Component)) {
        if let Some(input) = &mut self.chrome.json {
            visitor(input);
        } else {
            visitor(&mut self.inspector);
            if let Some(secret) = &mut self.secret {
                visitor(&mut secret.input);
            }
            if let Some(leading) = &mut self.leading_choice {
                visitor(&mut leading.select);
            }
        }
        visitor(&mut self.actions);
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        rendering::render(self, ctx);
    }

    fn handle_event(&mut self, ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        if self.handle_action_focus(ctx, event) {
            return EventPropagation::Stop;
        }
        if self.chrome.json.is_some() {
            if self.handle_settings_chrome(ctx, event) {
                return EventPropagation::Stop;
            }
            if self.handle_actions(ctx, event) {
                return EventPropagation::Stop;
            }
            return self.chrome.json.as_mut().unwrap().handle_event(ctx, event);
        }
        if let Some(leading) = &mut self.leading_choice
            && Component::handle_event(&mut leading.select, ctx, event) == EventPropagation::Stop
        {
            self.reconcile_model();
            return EventPropagation::Stop;
        }
        // 弹层命中优先于页脚；取消无效普通输入仍沿用原独立关闭合同。
        let popup_hit = event
            .pointer_position()
            .is_some_and(|point| self.inspector.property_popup_contains_world_point(point));
        if popup_hit {
            return Component::handle_event(&mut self.inspector, ctx, event);
        }
        if self.handle_settings_chrome(ctx, event) {
            return EventPropagation::Stop;
        }
        if self.handle_actions(ctx, event) {
            return EventPropagation::Stop;
        }
        if Component::handle_event(&mut self.inspector, ctx, event) == EventPropagation::Stop {
            self.reconcile_model();
            return EventPropagation::Stop;
        }
        if self.handle_secret_event(ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        EventPropagation::Continue
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
