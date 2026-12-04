//! Hierarchy 右键状态命令。

use serde_json::json;

use crate::editor::workbench::{EditorAction, EditorWorkbench, EditorWorkbenchCommand};

impl EditorWorkbench {
    pub(super) fn queue_hierarchy_state_command(&self, key: &str, entity_id: &str) {
        let (entity_ids, entity) = self.read_state(|state| {
            let ids = if state.selected_entity_ids.contains(&entity_id.to_string()) {
                state.selected_entity_ids.clone()
            } else {
                vec![entity_id.to_string()]
            };
            let entity = state
                .entities
                .iter()
                .find(|item| item.id == entity_id)
                .cloned();
            (ids, entity)
        });
        let Some(entity) = entity else {
            return;
        };
        let (command, payload) = match key {
            "hierarchy/toggle_active" => (
                "hierarchy/set_active",
                json!({"entity_ids": entity_ids, "value": !entity.active}),
            ),
            "hierarchy/toggle_hidden" => (
                "hierarchy/set_hidden",
                json!({"entity_ids": entity_ids, "value": !entity.hidden}),
            ),
            "hierarchy/toggle_locked" => (
                "hierarchy/set_locked",
                json!({"entity_ids": entity_ids, "value": !entity.locked}),
            ),
            key if key.starts_with("hierarchy/set_layer/") => (
                "hierarchy/set_layer",
                json!({
                    "entity_ids": entity_ids,
                    "layer": key.rsplit('/').next().unwrap_or("default"),
                }),
            ),
            _ => return,
        };
        self.dispatch_action(EditorAction::QueueHostCommand(
            EditorWorkbenchCommand::new(command).with_payload(payload.to_string()),
        ));
    }
}
