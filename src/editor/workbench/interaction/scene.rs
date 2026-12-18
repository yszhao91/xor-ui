//! Scene Canvas 选取与输入转发。

use xor_ui::core::component::{Component, EventPropagation};
use xor_ui::core::{EventCtx, Rect, UiEvent};

use super::super::*;

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn dispatch_scene_chrome_event(
        &self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if self.inline_play() {
            return EventPropagation::Continue;
        }
        let Some(local) = self.event_to_local(event) else {
            return EventPropagation::Continue;
        };
        let Some(point) = local.pointer_position() else {
            return EventPropagation::Continue;
        };
        let Some(rect) = self
            .dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find_map(|(id, rect)| (id == "scene").then(|| Self::dock_content_rect(rect)))
        else {
            return EventPropagation::Continue;
        };
        let control = self.read_state(|state| {
            panels::scene_view_controls(rect, state).any(|(_, bounds)| bounds.contains(point))
                || panels::viewport_chrome_command_at(rect, state, point).is_some()
        });
        if !control {
            return EventPropagation::Continue;
        }
        if local.is_primary_pointer_event(xor_ui::PointerPhase::Click) {
            if self.handle_scene_click(ctx, &local, rect) {
                ctx.request_redraw();
                return EventPropagation::Stop;
            }
        } else if local.is_pointer_event(xor_ui::PointerPhase::Down)
            || local.is_pointer_event(xor_ui::PointerPhase::Up)
        {
            return EventPropagation::Stop;
        }
        EventPropagation::Continue
    }

    pub(in crate::editor::workbench) fn handle_scene_click(
        &self,
        _ctx: &mut EventCtx,
        event: &UiEvent,
        rect: Rect,
    ) -> bool {
        let Some(point) = event.pointer_position() else {
            return false;
        };
        let view_control = self.read_state(|state| {
            panels::scene_view_controls(rect, state).find(|(_, bounds)| bounds.contains(point))
        });
        if let Some((mode, _)) = view_control {
            self.dispatch_action(EditorAction::SetSceneViewMode(mode));
            return true;
        }
        let chrome_command =
            self.read_state(|state| panels::viewport_chrome_command_at(rect, state, point));
        if let Some(command_id) = chrome_command {
            return self.trigger_viewport_chrome_command(&command_id);
        }
        self.select_scene_entity_at(event, rect)
    }

    pub(in crate::editor::workbench) fn select_scene_entity_at(
        &self,
        event: &UiEvent,
        rect: Rect,
    ) -> bool {
        // Alt手势属于相机公转，释放后合成Click也不能改变作者选择。
        if event.pointer_modifiers().alt {
            return false;
        }
        let Some(point) = event.pointer_position() else {
            return false;
        };
        let frames =
            self.read_state(|state| Self::scene_entity_frames(rect, &state.entities, state));
        for (entity, frame) in frames.into_iter().rev() {
            if frame.contains(point) {
                let modifiers = event.pointer_modifiers();
                let (mut selected, is_selected) = self.read_state(|state| {
                    (
                        state.selected_entity_ids.clone(),
                        state.selected_entity_ids.contains(&entity.id),
                    )
                });
                if modifiers.shift || modifiers.ctrl || modifiers.meta {
                    if is_selected && selected.len() > 1 {
                        selected.retain(|entity_id| entity_id != &entity.id);
                    } else if !is_selected {
                        selected.push(entity.id.clone());
                    }
                } else {
                    selected = vec![entity.id.clone()];
                }
                let primary_id = selected
                    .last()
                    .cloned()
                    .unwrap_or_else(|| entity.id.clone());
                self.dispatch_action(EditorAction::SelectEntities {
                    entity_ids: selected,
                    primary_id,
                });
                return true;
            }
        }
        false
    }

    pub(in crate::editor::workbench) fn dispatch_scene_canvas_event(
        &self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if self.inline_play() {
            return EventPropagation::Continue;
        }
        let Some(local_event) = self.event_to_local(event) else {
            return EventPropagation::Continue;
        };
        let Some(point) = local_event.pointer_position() else {
            return EventPropagation::Continue;
        };
        let Some(content_rect) = self
            .dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find_map(|(panel_id, panel_rect)| {
                (panel_id == "scene").then(|| Self::dock_content_rect(panel_rect))
            })
        else {
            return EventPropagation::Continue;
        };
        let viewport = self.read_state(|state| Self::scene_viewport_rect(content_rect, state));
        if !viewport.contains(point) {
            return EventPropagation::Continue;
        }
        if local_event.is_primary_pointer_event(xor_ui::core::PointerPhase::Click)
            && self.read_state(|state| {
                panels::viewport_chrome_command_at(content_rect, state, point).is_some()
            })
        {
            return EventPropagation::Continue;
        }

        self.with_scene_canvas_mut(|scene_canvas| {
            panels::configure_scene_canvas(scene_canvas, viewport);
            scene_canvas.update_transform(&self.transform.world_transform);
            scene_canvas.synchronize_interaction_viewport();
            Component::handle_event(scene_canvas, ctx, event)
        })
    }
}
