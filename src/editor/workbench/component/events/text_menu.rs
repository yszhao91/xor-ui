//! 文本弹层先于对象/场景右键菜单；仍调用原面板分发以保留筛选和提交消费者。
use super::super::super::*;
use crate::{EventCtx, Input};

fn owns(input: &Input, event: &UiEvent, trigger: bool) -> bool {
    input.text_context_menu_is_open()
        || (trigger
            && event
                .pointer_position()
                .is_some_and(|point| input.hit_test(point.x, point.y)))
}

#[cfg(test)]
mod tests;

impl EditorWorkbench {
    pub(super) fn dispatch_text_context_event(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let trigger = event
            .is_pointer_button_event(crate::PointerPhase::Down, crate::PointerButton::Right)
            || event
                .is_pointer_button_event(crate::PointerPhase::Click, crate::PointerButton::Right);
        let active = self.dock_layout.get_active_panel_rects();
        for (id, rect) in active {
            let target = self.read_state(|state| match id.as_str() {
                "tools" => state
                    .command_shelf
                    .owns_search_context_event(event, trigger),
                "hierarchy" => owns(&state.hierarchy_search, event, trigger),
                "project" => owns(&state.project_search, event, trigger),
                "console" => owns(&state.console_input, event, trigger),
                "output_log" => owns(&state.output_log_search, event, trigger),
                "ai_assistant" => owns(&state.ai_input, event, trigger),
                "inspector" => {
                    state.selected_inspector().property_popup_is_open()
                        || (trigger
                            && self
                                .transform
                                .event_point_to_local(event)
                                .is_some_and(|point| Self::dock_content_rect(rect).contains(point)))
                }
                _ => state.tool_panel_sessions.get(&id).is_some_and(|session| {
                    session
                        .inputs
                        .values()
                        .any(|input| owns(input, event, trigger))
                }),
            });
            if !target {
                continue;
            }
            let propagation = match id.as_str() {
                "tools" => self.dispatch_tool_shelf_event(ctx, event),
                "hierarchy" => self.dispatch_hierarchy_search_event(ctx, event),
                "project" => self.dispatch_project_search_event(ctx, event),
                "console" => self.dispatch_console_event(ctx, event),
                "output_log" => self.dispatch_output_log_event(ctx, event),
                "inspector" => self.dispatch_inspector_event(ctx, event),
                "ai_assistant" => self.with_state(|state| {
                    // 菜单 Enter 选择动作，不能作为 AI 发送键；补全从修改后的同一输入推导。
                    let result = Component::handle_event(&mut state.ai_input, ctx, event);
                    panels::ai::composer::refresh(state);
                    result
                }),
                _ => self.dispatch_tool_panel_event(ctx, event),
            };
            if propagation == EventPropagation::Stop {
                return propagation;
            }
        }
        EventPropagation::Continue
    }
}
