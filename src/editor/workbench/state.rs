//! 编辑器工作台状态与 Inspector 会话。

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use self::assets::AssetDragState;
use self::console::ConsoleSession;
pub(super) use self::hierarchy::HierarchyDragState;
use self::output_log::OutputLogSession;
use super::EditorAsset;
use super::EditorWorkbenchCommand;
use super::host::EditorToolPanelRequest;
use super::host::RegisteredHostPanel;
use super::model::{
    AssetFilter, EditorEntity, SceneEditModeId, SceneEditModeRegistry, SceneEditModeStack,
    SceneToolMode, SceneViewMode,
};
use super::{
    EditorAiModel, EditorComponentCatalog, EditorHostPanelModel, EditorObjectCatalog,
    EditorSceneDocument, EditorSceneDocumentModel, EditorSettingKind, EditorSettingsModel,
    EditorWorkbenchProfile, ViewportChromeModel,
};
use xor_ui::{
    EditorInspector, Input, InputConfig, InspectorDocument, InspectorSession, InspectorValue, t,
};

#[derive(Debug, Clone)]
pub(super) struct EditorWorkbenchState {
    pub(super) file_inspector: Option<super::file_context::FileInspector>,
    pub(super) resource_documents: std::collections::BTreeMap<String, u64>,
    pub(super) document_tools: Option<(String, Vec<crate::CommandPaletteItem>)>,
    pub(super) active_text_path: Option<String>,
    pub(super) document_tools_revision: u64,
    pub(super) text_status_revision: u64,
    pub(super) document_ui: Option<EditorWorkbenchProfile>,
    /// 原App会话的共享投影；不签发新项目身份。
    pub(super) workspace_session_id: Option<String>,
    pub(super) project_browser: super::project_browser::ProjectBrowserState,
    pub(super) profile: EditorWorkbenchProfile,
    pub(super) entities: Vec<EditorEntity>,
    pub(super) selected_entity_id: String,
    pub(super) selected_entity_ids: Vec<String>,
    pub(super) expanded_entity_ids: Vec<String>,
    pub(super) hierarchy_scroll_row: usize,
    pub(super) hierarchy_search: Input,
    pub(super) scene_hierarchy_revision: u64,
    pub(super) scene_documents_revision: u64,
    pub(super) scene_selection_revision: u64,
    pub(super) viewport_chrome: ViewportChromeModel,
    pub(super) context_menu_items: HashMap<super::EditorContextArea, Vec<xor_ui::ContextMenuItem>>,
    pub(super) host_managed_context_menu: bool,
    pub(super) context_menu_request: Option<(super::EditorContextArea, xor_ui::Point, bool)>,
    pub(super) last_tool_command: Option<(SceneEditModeId, String)>,
    pub(super) hierarchy_drag: Option<HierarchyDragState>,
    pub(super) asset_root_path: String,
    pub(super) assets: Vec<EditorAsset>,
    pub(super) asset_previews: Arc<HashMap<String, xor_ui::AssetPreview>>,
    pub(super) asset_catalog_revision: u64,
    pub(super) selected_asset_id: Option<String>,
    pub(super) asset_filter: AssetFilter,
    pub(super) asset_scroll_row: usize,
    pub(super) project_search: Input,
    pub(super) project_directory: xor_ui::Select,
    pub(super) asset_directory: String,
    pub(super) asset_search_query: String,
    pub(super) asset_source_index: HashMap<String, usize>,
    pub(super) asset_search_index: HashMap<String, String>,
    pub(super) visible_asset_indices: Vec<usize>,
    pub(super) asset_drag: Option<AssetDragState>,
    pub(super) scene_tool: SceneToolMode,
    pub(super) scene_edit_mode_registry: SceneEditModeRegistry,
    pub(super) scene_edit_modes: SceneEditModeStack,
    pub(super) scene_view_mode: SceneViewMode,
    pub(super) console_input: Input,
    pub(super) text_documents: super::text_documents::TextDocuments,
    pub(super) terminal: super::terminal::sessions::TerminalSessions,
    pub(super) output_log_search: Input,
    pub(super) chat_editors: HashMap<String, super::chat_editors::ChatEditorView>,
    pub(super) routed_chat_editor: Option<String>,
    pub(super) ai_input: Input,
    pub(super) command_shelf: crate::general::CommandShelf,
    pub(super) ribbon_category: String,
    pub(super) ai_model: EditorAiModel,
    pub(super) ai_transcript: ai::AiTranscriptViewState,
    pub(super) ai_composer: ai::AiComposerViewState,
    /// 跨Chat作用域的唯一按压回执；候选、正文和滚动仍各归原视图。
    pub(super) ai_completion_press: ai::AiCompletionPress,
    pub(super) collection_scroll_drag:
        Option<super::interaction::collection_scroll::CollectionScrollDrag>,
    pub(super) host_panel_scroll_rows: HashMap<String, usize>,
    pub(super) row_scroll_drag: Option<super::interaction::row_scroll::RowScrollDrag>,
    pub(super) console: ConsoleSession,
    pub(super) output_log: OutputLogSession,
    pub(super) host_menu_states: Vec<super::EditorMenuItemState>,
    pub(super) document_menu_states: Vec<super::EditorMenuItemState>,
    pub(super) host_menu_revision: u64,
    pub(super) host_panel_catalog_revision: u64,
    pub(super) open_menu: Option<String>,
    pub(super) hovered_toolbar_key: Option<String>,
    pub(super) hovered_viewport_command: Option<String>,
    pub(super) hovered_entity_id: Option<view_interaction::ViewHover<String>>,
    pub(super) hovered_asset_id: Option<view_interaction::ViewHover<String>>,
    pub(super) hovered_asset_filter: Option<view_interaction::ViewHover<AssetFilter>>,
    pub(super) play_mode: bool,
    pub(super) camera_drag: Option<&'static str>,
    pub(super) inline_play: bool,
    pub(super) runtime_paused: bool,
    pub(super) runtime_clock: (u64, f64, bool),
    pub(super) runtime_initializing: bool,
    pub(super) entity_inspectors: HashMap<String, EditorInspector>,
    /// 无领域文档时的空属性控件，不具有场景对象身份或作者状态。
    pub(super) empty_inspector: EditorInspector,
    /// 单一工具配置挂载槽，不进入实体/选区注册表。
    pub(super) tool_inspector: Option<EditorInspector>,
    pub(super) inspector_update_pending: bool,
    pub(super) inspector_operation: Option<String>,
    pub(super) inspector_edit_request: Option<String>,
    pub(super) inspector_component_insertion_enabled: bool,
    pub(super) host_commands: Vec<EditorWorkbenchCommand>,
    pub(super) component_catalog: EditorComponentCatalog,
    pub(super) object_catalog: EditorObjectCatalog,
    pub(super) project_settings: EditorSettingsModel,
    pub(super) editor_settings: EditorSettingsModel,
    pub(super) scene_name: String,
    pub(super) scene_modified: bool,
    pub(super) host_status_metrics: Vec<(String, String, String)>,
    pub(super) scene_documents: EditorSceneDocumentModel,
    pub(super) host_panel_models: HashMap<String, EditorHostPanelModel>,
    pub(super) registered_host_panels: HashMap<String, RegisteredHostPanel>,
    pub(super) tool_panel_sessions: HashMap<String, tool_panel::EditorToolPanelSession>,
    pub(super) registered_tool_panels: HashSet<String>,
    pub(super) tool_panel_requests: Vec<EditorToolPanelRequest>,
}

pub(super) type SharedWorkbenchState = Arc<Mutex<EditorWorkbenchState>>;

pub(super) mod ai;
mod assets;
mod console;
mod hierarchy;
pub(super) mod output_log;
pub(super) mod tool_panel;

mod initialization;
mod selection;
mod tool_inspector;
pub(super) mod view_interaction;
