//! 原 AI 视口的滚动与捕获；消息、所有批准卡和工具历史使用同一偏移。
use super::*;
impl EditorWorkbench {
    pub(super) fn handle_ai_transcript_event(
        &self,
        ctx: &mut EventCtx,
        event: &UiEvent,
        panel: Rect,
    ) -> bool {
        let bounds = panels::ai::transcript::rect(panel);
        if let UiEvent::Wheel(wheel) = event
            && self
                .transform
                .world_point_to_local(wheel.position)
                .is_some_and(|point| bounds.contains(point))
        {
            self.with_state(|state| {
                let amount = wheel.delta_y
                    * match wheel.wheel_type {
                        crate::core::WheelType::Line => 54.0,
                        crate::core::WheelType::Pixel => 1.0,
                        crate::core::WheelType::Page => bounds.height,
                    };
                state.ai_transcript.offset_from_bottom = (state.ai_transcript.offset_from_bottom
                    + amount)
                    .clamp(0.0, state.ai_transcript.max_offset);
            });
            return true;
        }
        if self.read_state(|state| state.ai_transcript.drag.is_some()) {
            if event.is_primary_pointer_event(PointerPhase::Up) {
                self.with_state(|state| state.ai_transcript.drag = None);
                ctx.release_pointer(self.component_id);
                return true;
            }
            if event.is_pointer_event(PointerPhase::Move)
                && let Some(point) = self.transform.event_point_to_local(event)
            {
                self.with_state(|state| {
                    if let Some((start_y, start_offset)) = state.ai_transcript.drag
                        && let Some(metrics) = panels::ai::transcript::scrollbar(state, bounds)
                    {
                        state.ai_transcript.offset_from_bottom = state.ai_transcript.max_offset
                            - metrics.offset_after_drag(start_offset, point.y - start_y);
                    }
                });
                return true;
            }
        }
        if event.is_primary_pointer_event(PointerPhase::Down)
            && let Some(point) = self.transform.event_point_to_local(event)
        {
            let handled = self.with_state(|state| {
                let Some(metrics) = panels::ai::transcript::scrollbar(state, bounds) else {
                    return false;
                };
                if !metrics.track.contains(point) {
                    return false;
                }
                if metrics.thumb.contains(point) {
                    state.ai_transcript.drag = Some((
                        point.y,
                        state.ai_transcript.max_offset - state.ai_transcript.offset_from_bottom,
                    ));
                } else {
                    state.ai_transcript.offset_from_bottom =
                        (state.ai_transcript.offset_from_bottom
                            + if point.y < metrics.thumb.y {
                                bounds.height
                            } else {
                                -bounds.height
                            })
                        .clamp(0.0, state.ai_transcript.max_offset);
                }
                true
            });
            if handled && self.read_state(|state| state.ai_transcript.drag.is_some()) {
                ctx.capture_pointer(self.component_id);
            }
            return handled;
        }
        false
    }
}
