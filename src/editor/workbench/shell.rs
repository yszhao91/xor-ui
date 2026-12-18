//! 工作台实例构造与默认布局装配。

use super::*;
mod detached;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum WorkbenchMode {
    Main,
    Detached,
}

impl EditorWorkbench {
    /// 浮动工作台的唯一逻辑尺寸下限；原生窗口约束、构造和缩放共用此策略。
    pub fn minimum_detached_size() -> (f32, f32) {
        (320.0, 240.0)
    }
    pub fn new(width: f32, height: f32) -> Self {
        Self::new_with_profile(width, height, EditorWorkbenchProfile::default())
    }

    /// 使用宿主配置创建工作台。领域菜单、工具栏和词汇均由宿主提供。
    pub fn new_with_profile(width: f32, height: f32, profile: EditorWorkbenchProfile) -> Self {
        let resolved_size = (width.max(320.0), height.max(MIN_WORKBENCH_HEIGHT));
        let mut initial_state = EditorWorkbenchState::new_for_profile(profile);
        Self::refresh_tool_shelf(&mut initial_state, &profile);
        let menu = Self::editor_menu_for_state(
            layout::menu_bar_rect(resolved_size),
            &initial_state,
            &profile,
        );
        let toolbar_rect = layout::toolbar_rect(resolved_size, &profile);
        let toolbar = Self::toolbar_for_state(toolbar_rect, &initial_state, &profile);
        let sidebar_toolbar = Self::sidebar_toolbar_for_state(&initial_state, &profile);
        let toolbar_model_key =
            presentation::ToolbarModelKey::capture(toolbar_rect, &initial_state);
        let status_rect = layout::status_bar_rect(resolved_size);
        let status_bar = Self::status_bar_for_state(status_rect, &initial_state, &profile);
        let status_model_key = presentation::StatusModelKey::capture(&initial_state);
        let menu_recent_paths = initial_state.scene_documents.recent_paths.clone();
        let state = Arc::new(Mutex::new(initial_state));
        let scene_canvas = Arc::new(Mutex::new(panels::new_scene_canvas(
            profile.scene.canvas_profile,
        )));
        let game_canvas = Arc::new(Mutex::new(panels::new_scene_canvas(
            xor_ui::CanvasRenderProfile::Game,
        )));
        let mut workbench = Self {
            workspace_tabs: Default::default(),
            component_id: ComponentId::new_v4(),
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            dock_layout: DockLayout::new(Rect::new(0.0, 0.0, 0.0, 0.0))
                .with_content_key_resolver(document_tabs::content_key)
                .with_root(Self::build_dock_root_for_domain(
                    layout::dock_bounds_for_profile(resolved_size.0, resolved_size.1, &profile)
                        .width,
                    resolved_size.1,
                    profile.layout,
                    profile.dock_labels,
                ))
                .with_tab_presentation_policy(move |panel| {
                    workspace::view_regions::presentation_for_profile(&profile, panel)
                })
                .with_panel_merge_policy(move |panel| {
                    workspace::sidebars::merge_only(&profile, panel)
                })
                .with_new_container_policy(workspace::containers::edge_metadata)
                .with_panel_renderer(Self::panel_renderer(
                    state.clone(),
                    scene_canvas.clone(),
                    game_canvas.clone(),
                )),
            state,
            scene_canvas,
            game_canvas,
            game_view_enabled: false,
            game_exclusive: false,
            menu,
            window_chrome: crate::WindowChrome::default(),
            titlebar_commands: Toolbar::new(Vec::new()),
            menu_recent_paths,
            menu_host_revision: 0,
            menu_panel_revision: 0,
            menu_edit_state: None,
            menu_edit_source: None,
            toolbar,
            sidebar_toolbar,
            sidebar_tabs: crate::NavigationRail::default(),
            sidebar_tabs_keys: Vec::new(),
            layout_reset_requested: false,
            sidebar_detached_keys: std::collections::HashSet::new(),
            toolbar_model_key,
            toolbar_layout_key: Self::presentation_rect_key(toolbar_rect),
            toolbar_model_rebuilds: 1,
            status_bar,
            status_model_key,
            status_layout_key: Self::presentation_rect_key(status_rect),
            status_style_key: None,
            status_model_rebuilds: 1,
            profile,
            document_profile_base: None,
            context_menu: ContextMenu::new(Vec::new()),
            context_target: None,
            context_pointer: None,
            scene_navigation_active: false,
            command_palette: CommandPalette::new(Vec::new()),
            picker: picker::WorkbenchPicker::new(),
            asset_picker: xor_ui::AssetPicker::default(),
            asset_picker_binding: None,
            prompt_dialog: prompt_dialog::WorkbenchTextPrompt::new(),
            document_close_dialog: document_close_dialog(),
            pending_document_close_id: None,
            pending_workspace_close_id: None,
            host_published: true,
            mode: WorkbenchMode::Main,
            size: (0.0, 0.0),
        };
        workbench.normalize_terminal_views();
        workbench.configure_view_headers();
        workbench.set_size(width, height);
        workbench
    }

    pub fn set_size(&mut self, width: f32, height: f32) {
        let (minimum_width, minimum_height) = match self.mode {
            WorkbenchMode::Main => (320.0, MIN_WORKBENCH_HEIGHT),
            WorkbenchMode::Detached => Self::minimum_detached_size(),
        };
        let resolved_width = width.max(minimum_width);
        let resolved_height = height.max(minimum_height);
        self.size = (resolved_width, resolved_height);
        if !self.host_published {
            return;
        }
        self.configure_command_palette();
        self.picker.set_size(resolved_width, resolved_height);
        self.prompt_dialog.set_size(resolved_width, resolved_height);
        self.dock_layout.set_bounds(self.dock_bounds());
        self.synchronize_menu_model();
        self.synchronize_toolbar_model();
        self.synchronize_status_model();
    }
}

mod dialog;
mod dock;
use dialog::document_close_dialog;

mod host;
