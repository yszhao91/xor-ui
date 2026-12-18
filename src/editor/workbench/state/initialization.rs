//! 工作台状态初始装配。
use super::*;
impl EditorWorkbenchState {
    /// 创建中性工作台状态；真实场景、资产和 Inspector 由宿主随后发布。
    pub(in crate::editor::workbench) fn new_for_profile(profile: EditorWorkbenchProfile) -> Self {
        let assets = Vec::new();
        let asset_search_index = assets::build_asset_search_index(&assets);
        let visible_asset_indices = (0..assets.len()).collect::<Vec<_>>();

        let workspace_id = "workspace_root";
        let entities = vec![
            EditorEntity::new(workspace_id, "Workspace")
                .with_tag("Workspace")
                .with_scene_note("Host workspace"),
        ];
        let default_entity_id = workspace_id;
        let scene_name = profile.bootstrap.scene_name;
        let scene_document_id = profile.bootstrap.document_id;

        let selected_entity_id = entities
            .iter()
            .find(|entity| entity.id == default_entity_id)
            .map(|entity| entity.id.clone())
            .or_else(|| entities.first().map(|entity| entity.id.clone()))
            .unwrap_or_else(|| workspace_id.to_string());
        let expanded_entity_ids = vec![workspace_id.to_string()];

        Self {
            document_ui: None,
            project_browser: Default::default(),
            workspace_session_id: None,
            profile,
            entities: entities.clone(),
            selected_entity_id: selected_entity_id.clone(),
            selected_entity_ids: vec![selected_entity_id.clone()],
            expanded_entity_ids,
            hierarchy_scroll_row: 0,
            hierarchy_search: Input::new(InputConfig::new()),
            scene_hierarchy_revision: 0,
            scene_documents_revision: 0,
            scene_selection_revision: 0,
            viewport_chrome: ViewportChromeModel::default(),
            context_menu_items: HashMap::new(),
            host_managed_context_menu: false,
            context_menu_request: None,
            last_tool_command: None,
            hierarchy_drag: None,
            asset_root_path: String::new(),
            assets: assets.clone(),
            asset_previews: Default::default(),
            asset_catalog_revision: 0,
            selected_asset_id: visible_asset_indices
                .first()
                .and_then(|index| assets.get(*index))
                .map(|asset| asset.id.clone()),
            asset_filter: AssetFilter::All,
            asset_scroll_row: 0,
            project_search: Input::new(InputConfig::new()),
            project_directory: xor_ui::Select::new(xor_ui::SelectConfig::new().options(
                crate::general::asset_directory::directory_options(Vec::new()),
            ))
            .value(""),
            asset_directory: String::new(),
            asset_search_query: String::new(),
            asset_source_index: Default::default(),
            asset_search_index,
            visible_asset_indices,
            asset_drag: None,
            scene_tool: SceneToolMode::Move,
            scene_edit_mode_registry: SceneEditModeRegistry::built_in(),
            scene_edit_modes: SceneEditModeStack::new(SceneEditModeId::new(
                profile.bootstrap.initial_edit_mode,
            )),
            scene_view_mode: profile.bootstrap.initial_view_mode,
            console_input: Input::new(InputConfig::new()),
            text_documents: Default::default(),
            resource_documents: Default::default(),
            file_inspector: None,
            active_text_path: None,
            document_tools: None,
            document_tools_revision: 0,
            text_status_revision: 0,
            terminal: super::super::terminal::sessions::TerminalSessions::default(),
            output_log_search: Input::new(InputConfig::new()),
            chat_editors: Default::default(),
            routed_chat_editor: None,
            ai_input: Input::new(InputConfig::new().placeholder(t("editor.ai_prompt_placeholder"))),
            command_shelf: crate::general::CommandShelf::default(),
            ribbon_category: profile
                .tool_shelf_menu_keys
                .first()
                .copied()
                .unwrap_or_default()
                .into(),
            ai_model: EditorAiModel::default(),
            ai_transcript: Default::default(),
            ai_composer: Default::default(),
            ai_completion_press: Default::default(),
            collection_scroll_drag: None,
            host_panel_scroll_rows: HashMap::new(),
            row_scroll_drag: None,
            console: ConsoleSession::default(),
            output_log: OutputLogSession::default(),
            host_menu_states: Vec::new(),
            document_menu_states: Vec::new(),
            host_menu_revision: 0,
            host_panel_catalog_revision: 0,
            open_menu: None,
            hovered_toolbar_key: None,
            hovered_viewport_command: None,
            hovered_entity_id: None,
            hovered_asset_id: None,
            hovered_asset_filter: None,
            play_mode: false,
            camera_drag: None,
            inline_play: false,
            runtime_paused: false,
            runtime_clock: (0, 0., false),
            runtime_initializing: false,
            empty_inspector: EditorInspector::new(InspectorSession::new(InspectorDocument::new(
                Vec::new(),
                Vec::new(),
            ))),
            entity_inspectors: HashMap::from([(
                workspace_id.to_string(),
                EditorInspector::new(InspectorSession::new(InspectorDocument::new(
                    vec![workspace_id.to_string()],
                    Vec::new(),
                ))),
            )]),
            tool_inspector: None,
            inspector_update_pending: false,
            inspector_operation: None,
            inspector_edit_request: None,
            inspector_component_insertion_enabled: true,
            host_commands: Vec::new(),
            component_catalog: super::super::host::reference_component_catalog(),
            object_catalog: super::super::host::reference_object_catalog(),
            project_settings: EditorSettingsModel::new(EditorSettingKind::Project),
            editor_settings: EditorSettingsModel::new(EditorSettingKind::Editor),
            scene_name: scene_name.to_string(),
            scene_modified: false,
            host_status_metrics: Vec::new(),
            scene_documents: EditorSceneDocumentModel {
                revision: 1,
                active_id: scene_document_id.to_string(),
                documents: vec![EditorSceneDocument::new(
                    scene_document_id,
                    scene_name,
                    "",
                    false,
                )],
                recent_paths: Vec::new(),
            },
            host_panel_models: HashMap::new(),
            registered_host_panels: HashMap::new(),
            tool_panel_sessions: HashMap::new(),
            registered_tool_panels: HashSet::new(),
            tool_panel_requests: Vec::new(),
        }
    }
}

impl Default for EditorWorkbenchState {
    /// 默认保持游戏域语义，便于历史测试和命令行回归稳定。
    fn default() -> Self {
        Self::new_for_profile(EditorWorkbenchProfile::default())
    }
}
