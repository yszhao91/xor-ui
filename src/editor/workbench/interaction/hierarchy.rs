//! Hierarchy 多选拖放与父子重组意图。

use std::collections::HashMap;

use serde_json::json;
use xor_ui::core::component::Component;
use xor_ui::core::{CursorIcon, EventCtx, EventPropagation, PointerPhase, Rect, UiEvent};

use super::super::state::HierarchyDragState;
use super::super::*;

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn handle_hierarchy_click(
        &self,
        ctx: &mut EventCtx,
        event: &UiEvent,
        rect: Rect,
    ) -> bool {
        let mut tree = self.read_state(|state| Self::hierarchy_tree_for_state(rect, state));
        if tree.handle_event(ctx, event) != EventPropagation::Stop {
            return false;
        }
        self.dispatch_action(EditorAction::SelectEntities {
            entity_ids: tree.get_selected_keys(),
            primary_id: tree
                .selected_key()
                .map(str::to_string)
                .unwrap_or_else(|| self.selected_entity_id()),
        });
        if self.read_state(|state| state.hierarchy_search.value().trim().is_empty()) {
            self.dispatch_action(EditorAction::SetExpandedEntities(tree.get_expanded_keys()));
        }
        true
    }

    pub(in crate::editor::workbench) fn dispatch_hierarchy_drag_event(
        &self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if !event.is_primary_pointer_event(PointerPhase::Down)
            && !event.is_pointer_event(PointerPhase::Move)
            && !event.is_primary_pointer_event(PointerPhase::Click)
        {
            return EventPropagation::Continue;
        }
        let Some(point) = event.pointer_position() else {
            return EventPropagation::Continue;
        };

        if event.is_primary_pointer_event(PointerPhase::Down) {
            let Some(content) = self.hierarchy_content_rect_at(point) else {
                return EventPropagation::Continue;
            };
            let tree = self.read_state(|state| Self::hierarchy_tree_for_state(content, state));
            if tree.key_at_point(point).is_none() {
                return EventPropagation::Continue;
            }
            if !self.handle_hierarchy_click(ctx, event, content) {
                return EventPropagation::Continue;
            }
            let selected = self.read_state(|state| state.selected_entity_ids.clone());
            self.with_state(|state| {
                state.hierarchy_drag = Some(HierarchyDragState::new(point, selected));
            });
            ctx.capture_pointer(self.component_id);
            return EventPropagation::Stop;
        }

        if event.is_pointer_event(PointerPhase::Move) {
            let Some(content) = self.hierarchy_content_rect() else {
                return EventPropagation::Continue;
            };
            let tree_rect = panels::hierarchy_tree_rect(content);
            let target_parent_id = tree_rect
                .contains(point)
                .then(|| {
                    self.read_state(|state| Self::hierarchy_tree_for_state(content, state))
                        .key_at_point(point)
                })
                .flatten();
            let allowed = tree_rect.contains(point)
                && self.read_state(|state| {
                    Self::can_reparent_selection(
                        &state.entities,
                        state
                            .hierarchy_drag
                            .as_ref()
                            .map_or(&[], |drag| drag.entity_ids.as_slice()),
                        target_parent_id.as_deref(),
                    )
                });
            let active = self.with_state(|state| {
                let Some(drag) = state.hierarchy_drag.as_mut() else {
                    return false;
                };
                drag.update(point, target_parent_id, allowed);
                drag.active
            });
            if active {
                let allowed = self
                    .read_state(|state| state.hierarchy_drag.as_ref().is_some_and(|x| x.allowed));
                ctx.set_cursor(if allowed {
                    CursorIcon::Grabbing
                } else {
                    CursorIcon::NotAllowed
                });
                ctx.request_redraw();
                return EventPropagation::Stop;
            }
            return EventPropagation::Continue;
        }

        let drag = self.with_state(|state| state.hierarchy_drag.take());
        let Some(drag) = drag else {
            return EventPropagation::Continue;
        };
        ctx.release_pointer(self.component_id);
        if drag.active && drag.allowed {
            self.dispatch_action(EditorAction::QueueHostCommand(
                EditorWorkbenchCommand::new("edit/reparent").with_payload(
                    json!({
                        "entity_ids": drag.entity_ids,
                        "parent_id": drag.target_parent_id,
                    })
                    .to_string(),
                ),
            ));
        }
        ctx.request_redraw();
        EventPropagation::Stop
    }

    fn hierarchy_content_rect_at(&self, point: Point) -> Option<Rect> {
        self.dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find_map(|(panel_id, panel_rect)| {
                (panel_id == "hierarchy" && panel_rect.contains(point))
                    .then(|| Self::dock_content_rect(panel_rect))
            })
    }

    fn hierarchy_content_rect(&self) -> Option<Rect> {
        self.dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find_map(|(panel_id, panel_rect)| {
                (panel_id == "hierarchy").then(|| Self::dock_content_rect(panel_rect))
            })
    }

    fn can_reparent_selection(
        entities: &[EditorEntity],
        entity_ids: &[String],
        target_parent_id: Option<&str>,
    ) -> bool {
        if entity_ids.is_empty() {
            return false;
        }
        if entities
            .iter()
            .any(|entity| entity_ids.contains(&entity.id) && entity.locked)
        {
            return false;
        }
        let parent_by_id: HashMap<&str, Option<&str>> = entities
            .iter()
            .map(|entity| (entity.id.as_str(), entity.parent_id.as_deref()))
            .collect();
        if let Some(target) = target_parent_id {
            if entity_ids.iter().any(|entity_id| entity_id == target) {
                return false;
            }
            if entity_ids
                .iter()
                .any(|entity_id| Self::is_ancestor(&parent_by_id, entity_id, target))
            {
                return false;
            }
        }
        entity_ids.iter().any(|entity_id| {
            parent_by_id
                .get(entity_id.as_str())
                .is_some_and(|parent_id| *parent_id != target_parent_id)
        })
    }

    fn is_ancestor(
        parent_by_id: &HashMap<&str, Option<&str>>,
        ancestor_id: &str,
        entity_id: &str,
    ) -> bool {
        let mut current = Some(entity_id);
        let mut remaining = parent_by_id.len();
        while let Some(current_id) = current {
            if current_id == ancestor_id {
                return true;
            }
            if remaining == 0 {
                return true;
            }
            remaining -= 1;
            current = parent_by_id.get(current_id).copied().flatten();
        }
        false
    }
}
