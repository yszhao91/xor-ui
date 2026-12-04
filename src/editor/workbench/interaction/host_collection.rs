//! 宿主集合面板的通用实体选择交互。

use xor_ui::core::component::Component;
use xor_ui::core::{EventCtx, EventPropagation, Rect, UiEvent};

use super::super::*;

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn handle_host_panel_click(
        &self,
        panel_id: &str,
        ctx: &mut EventCtx,
        event: &UiEvent,
        rect: Rect,
    ) -> bool {
        let mut tree =
            self.read_state(|state| Self::host_panel_tree_for_state(panel_id, rect, state));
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
        true
    }
}
