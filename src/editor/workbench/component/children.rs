//! 可见编辑控件注册；切换功能页后隐藏属性输入不能继续拥有焦点。
use super::super::*;
impl EditorWorkbench {
    pub(super) fn visit_workbench_children(&mut self, visitor: &mut dyn FnMut(&mut dyn Component)) {
        if self.game_exclusive {
            self.with_game_canvas_mut(|canvas| visitor(canvas));
            return;
        }
        // 注册前按本宿主原树刷新投影，不能用另一窗口上次留下的文件属性状态删焦点。
        self.synchronize_file_inspector();
        self.configure_scm_actions(None);
        visitor(&mut self.dock_layout);
        {
            let mut scene_canvas = self
                .scene_canvas
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            visitor(&mut *scene_canvas);
        }
        self.with_game_canvas_mut(|canvas| visitor(canvas));
        if self.mode == WorkbenchMode::Main {
            visitor(&mut self.menu);
            if self.profile.custom_window_chrome {
                visitor(&mut self.window_chrome);
            }
            if layout::toolbar_height(&self.profile) > 0.0 || self.document_toolbar_rect().is_some()
            {
                visitor(&mut self.toolbar);
            }
            if !self.profile.sidebar_panel_keys.is_empty() {
                visitor(&mut self.sidebar_tabs);
            }
        }
        let ai_panel = self.ai_panel_rect();
        let visible = self
            .dock_layout
            .get_active_panel_rects()
            .into_iter()
            .map(|(key, _)| key)
            .collect::<Vec<_>>();
        let inspector_visible = self
            .dock_layout
            .get_active_panel_rects()
            .iter()
            .any(|(key, _)| key == "inspector");
        let tools_visible = self
            .dock_layout
            .get_active_panel_rects()
            .iter()
            .any(|(key, _)| key == "tools");
        let terminal_visible = self
            .dock_layout
            .get_active_panel_rects()
            .iter()
            .any(|(key, _)| key == "terminal");
        let mut state = self.state.lock().expect("editor workbench state poisoned");
        if state.project_browser.enabled {
            if visible.iter().any(|key| key == "explorer")
                && !state.project_browser.chrome.root_collapsed
            {
                visitor(&mut state.project_browser.explorer);
                if let Some((_, bounds)) = self
                    .dock_layout
                    .get_active_panel_rects()
                    .into_iter()
                    .find(|(key, _)| key == "explorer")
                {
                    let body = project_browser::chrome::root_body(
                        Self::dock_content_rect(bounds),
                        &state.project_browser.chrome,
                    );
                    if project_browser::inline_edit::geometry::configure(
                        &mut state.project_browser,
                        body,
                        self.transform.world_transform,
                    ) && let Some(edit) = state.project_browser.inline.as_mut()
                    {
                        visitor(&mut edit.input);
                    }
                }
            }
            if visible.iter().any(|key| key == "project") {
                visitor(&mut state.project_browser.resources);
            }
        }
        for (path, document) in &mut state.text_documents {
            if visible.contains(&super::super::text_documents::panel_key(path)) {
                visitor(document);
            }
        }
        if terminal_visible {
            visitor(&mut *state.terminal);
        }
        if tools_visible {
            visitor(&mut state.command_shelf);
        }
        if (!state.project_browser.enabled || state.project_browser.catalog)
            && visible.iter().any(|key| key == "project")
        {
            visitor(&mut state.project_search);
            visitor(&mut state.project_directory);
        }
        if visible.iter().any(|key| key == "hierarchy") {
            visitor(&mut state.hierarchy_search);
        }
        if visible.iter().any(|key| key == "console") {
            visitor(&mut state.console_input);
        }
        if visible.iter().any(|key| key == "output_log") {
            visitor(&mut state.output_log_search);
            if let Some((_, rect)) = self
                .dock_layout
                .get_active_panel_rects()
                .into_iter()
                .find(|(key, _)| key == "output_log")
            {
                let view = panels::output_log::row_viewport(Self::dock_content_rect(rect));
                let state::EditorWorkbenchState {
                    output_log,
                    output_log_search,
                    ..
                } = &mut *state;
                output_log.configure_edit_target(
                    view.bounds,
                    &self.transform.world_transform,
                    output_log_search.value(),
                );
                visitor(output_log);
            }
        }
        let editors = state
            .chat_editors
            .keys()
            .filter(|id| visible.contains(id))
            .cloned()
            .collect::<Vec<_>>();
        for id in editors {
            if let Some((_, rect)) = self
                .dock_layout
                .get_active_panel_rects()
                .into_iter()
                .find(|(key, _)| key == &id)
            {
                state.with_chat_editor(&id, |s| {
                    self.bind_ai_action_source(&id, s);
                    let rect = Self::dock_content_rect(rect);
                    panels::ai::configure_input(s, rect);
                    panels::ai::header::configure(s, rect, self.transform.world_transform);
                    s.ai_transcript.configure_edit_target(
                        panels::ai::transcript::rect(rect),
                        &self.transform.world_transform,
                    );
                    visitor(&mut s.ai_transcript);
                    visitor(&mut s.ai_input);
                    panels::ai::header::visit_controls(s, visitor);
                });
            }
        }
        if let Some(rect) = ai_panel {
            self.bind_ai_action_source("ai_assistant", &mut state);
            panels::ai::configure_input(&mut state, rect);
            panels::ai::header::configure(&mut state, rect, self.transform.world_transform);
            state.ai_transcript.configure_edit_target(
                panels::ai::transcript::rect(rect),
                &self.transform.world_transform,
            );
            visitor(&mut state.ai_transcript);
            visitor(&mut state.ai_input);
            panels::ai::header::visit_controls(&mut state, visitor);
        }
        for (key, session) in &mut state.tool_panel_sessions {
            if !visible.contains(key) {
                continue;
            }
            for input in session.inputs.values_mut() {
                visitor(input);
            }
            if session.model.presentation == crate::EditorToolPanelPresentation::SourceControl {
                session.scm_actions.visit_controls(visitor);
            }
        }
        if inspector_visible && state.file_inspector.is_none() && state.has_inspector_content() {
            visitor(state.selected_inspector_mut());
        }
        drop(state);
        visitor(&mut self.context_menu);
        visitor(&mut self.command_palette);
        visitor(&mut self.picker);
        visitor(&mut self.asset_picker);
        visitor(&mut self.prompt_dialog);
        visitor(&mut self.document_close_dialog);
    }
}
