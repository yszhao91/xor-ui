use super::EditorWorkbenchCommand;
use super::model::{AssetFilter, SceneEditModeId, SceneToolMode, SceneViewMode};
use super::state::EditorWorkbenchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum EditorAction {
    SelectEntities {
        entity_ids: Vec<String>,
        primary_id: String,
    },
    SetExpandedEntities(Vec<String>),
    SetHierarchyScrollRow(usize),
    SelectAsset(String),
    SetAssetFilter(AssetFilter),
    SetAssetScrollRow(usize),
    SetSceneTool(SceneToolMode),
    SetSceneEditMode(SceneEditModeId),
    PopSceneEditMode,
    SetSceneViewMode(SceneViewMode),
    TogglePlayMode,
    TogglePauseMode,
    StepRuntime,
    SetOpenMenu(Option<String>),
    SetHoveredToolbarKey(Option<String>),
    RecordConsoleCommand(String),
    QueueHostCommand(EditorWorkbenchCommand),
    SubmitConsoleInput,
}

impl EditorWorkbenchState {
    pub(super) fn apply_action(&mut self, action: EditorAction) {
        match action {
            EditorAction::SelectEntities {
                entity_ids,
                primary_id,
            } => self.select_entities(entity_ids, &primary_id),
            EditorAction::SetExpandedEntities(entity_ids) => {
                self.set_expanded_entities(entity_ids);
            }
            EditorAction::SetHierarchyScrollRow(row) => self.set_hierarchy_scroll_row(row),
            EditorAction::SelectAsset(asset_id) => self.select_asset(&asset_id),
            EditorAction::SetAssetFilter(filter) => self.apply_asset_filter(filter),
            EditorAction::SetAssetScrollRow(row) => self.set_asset_scroll_row(row),
            EditorAction::SetSceneTool(tool) => self.set_scene_tool(tool),
            EditorAction::SetSceneEditMode(mode) => {
                self.set_scene_edit_mode(mode);
            }
            EditorAction::PopSceneEditMode => {
                self.pop_scene_edit_mode();
            }
            EditorAction::SetSceneViewMode(mode) => self.set_scene_view_mode(mode),
            EditorAction::TogglePlayMode => {
                // 宿主接管的工作台只发命令，启动可能异步、失败或被拒绝。
                if !self.profile.persistent_toolbar() {
                    self.toggle_play_mode();
                }
                self.host_commands
                    .push(EditorWorkbenchCommand::new("runtime/toggle_play"));
            }
            EditorAction::TogglePauseMode => {
                if self.play_mode && !self.runtime_initializing {
                    if !self.profile.persistent_toolbar() {
                        self.runtime_paused = !self.runtime_paused;
                    }
                    self.host_commands
                        .push(EditorWorkbenchCommand::new("runtime/toggle_pause"));
                }
            }
            EditorAction::StepRuntime => {
                if self.play_mode && self.runtime_paused && !self.runtime_initializing {
                    self.host_commands
                        .push(EditorWorkbenchCommand::new("runtime/step"));
                }
            }
            EditorAction::SetOpenMenu(open_menu) => self.set_open_menu(open_menu),
            EditorAction::SetHoveredToolbarKey(key) => self.set_hovered_toolbar_key(key),
            EditorAction::RecordConsoleCommand(command) => self.record_console_command(command),
            EditorAction::QueueHostCommand(command) => self.host_commands.push(command),
            EditorAction::SubmitConsoleInput => {
                if let Some(command) = self.submit_console_input() {
                    self.host_commands
                        .push(EditorWorkbenchCommand::new("console/execute").with_payload(command));
                }
            }
        }
    }
}
