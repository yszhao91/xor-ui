//! 浮动工作台的独立Canvas装配，共享内容状态。
use super::super::*;
use super::dialog::document_close_dialog;
impl EditorWorkbench {
    /// 为原生独立窗口创建共享编辑器状态、独立 Canvas 的单面板工作台。
    pub fn detached_from(&self, tab: DockPanelTab, width: f32, height: f32) -> Self {
        let container = self.panel_container_for_tab(&tab.key).unwrap_or_else(|| {
            workspace::containers::metadata(self.default_region_for_new_view(&tab.key))
        });
        let mut detached = self
            .detached_from_container(tab, container, width, height)
            .expect("原提供者容器资格有效");
        detached.activate_detached_host();
        detached
    }

    /// 原生宿主转移入口，保留原来源角色；校验失败不触碰source。
    pub fn detached_from_container(
        &self,
        tab: DockPanelTab,
        container: crate::core::DockContainerMetadata,
        width: f32,
        height: f32,
    ) -> Result<Self, String> {
        let root = DockNode::Panel {
            id: format!("detached:{}", tab.key),
            tabs: vec![tab],
            active_tab: 0,
            container,
        };
        Self::validate_dock_layouts([&root])?;
        Ok(self.detached_with_root(root, width, height))
    }

    pub(in crate::editor::workbench) fn detached_with_root(
        &self,
        root: DockNode,
        width: f32,
        height: f32,
    ) -> Self {
        let state = Arc::clone(&self.state);
        let profile = self.profile;
        let (minimum_width, minimum_height) = Self::minimum_detached_size();
        let resolved_size = (width.max(minimum_width), height.max(minimum_height));
        let toolbar_rect = layout::toolbar_rect(resolved_size, &profile);
        let status_rect = layout::status_bar_rect(resolved_size);
        let (menu, menu_recent_paths, toolbar, toolbar_model_key, status_bar, status_model_key) =
            self.read_state(|state| {
                (
                    Self::editor_menu_for_state(
                        layout::menu_bar_rect(resolved_size),
                        state,
                        &profile,
                    ),
                    state.scene_documents.recent_paths.clone(),
                    Self::toolbar_for_state(toolbar_rect, state, &profile),
                    presentation::ToolbarModelKey::capture(toolbar_rect, state),
                    Self::status_bar_for_state(status_rect, state, &profile),
                    presentation::StatusModelKey::capture(state),
                )
            });
        let scene_canvas = Arc::new(Mutex::new(panels::new_scene_canvas(
            profile.scene.canvas_profile,
        )));
        let game_canvas = Arc::new(Mutex::new(panels::new_scene_canvas(
            xor_ui::CanvasRenderProfile::Game,
        )));
        let mut workbench = Self {
            document_profile_base: None,
            workspace_tabs: Default::default(),
            component_id: ComponentId::new_v4(),
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            dock_layout: DockLayout::new(Rect::new(0.0, 0.0, width, height))
                .with_root(root)
                .with_tab_presentation_policy(move |panel| {
                    if profile.compact_shell {
                        workspace::view_regions::presentation(panel)
                    } else {
                        crate::core::DockTabPresentation::Document
                    }
                })
                .with_panel_merge_policy(move |panel| {
                    workspace::sidebars::merge_only(&profile, panel)
                })
                .with_content_key_resolver(document_tabs::content_key)
                .with_new_container_policy(workspace::containers::edge_metadata)
                .with_panel_renderer(Self::panel_renderer(
                    Arc::clone(&state),
                    Arc::clone(&scene_canvas),
                    Arc::clone(&game_canvas),
                )),
            state,
            scene_canvas,
            game_canvas,
            game_view_enabled: self.game_view_enabled,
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
            sidebar_toolbar: self
                .read_state(|state| Self::sidebar_toolbar_for_state(state, &profile)),
            toolbar_model_key,
            sidebar_tabs: crate::NavigationRail::default(),
            sidebar_tabs_keys: Vec::new(),
            layout_reset_requested: false,
            sidebar_detached_keys: std::collections::HashSet::new(),
            toolbar_layout_key: Self::presentation_rect_key(toolbar_rect),
            toolbar_model_rebuilds: 1,
            status_bar,
            status_model_key,
            status_layout_key: Self::presentation_rect_key(status_rect),
            status_style_key: None,
            status_model_rebuilds: 1,
            profile,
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
            host_published: false,
            mode: WorkbenchMode::Detached,
            size: (0.0, 0.0),
        };
        workbench.normalize_terminal_views();
        workbench.configure_view_headers();
        workbench.set_size(width, height);
        workbench
    }

    pub(super) fn panel_renderer(
        state: SharedWorkbenchState,
        scene_canvas: panels::SharedSceneCanvas,
        game_canvas: panels::SharedSceneCanvas,
    ) -> DockPanelRenderer {
        Arc::new(move |panel_id, rect, ctx| {
            let mut state = state
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            panels::render_panel(panel_id, rect, ctx, &mut state, &scene_canvas, &game_canvas);
        })
    }
}
