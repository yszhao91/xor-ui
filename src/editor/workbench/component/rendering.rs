//! 工作台绘制组合，不承载输入和宿主状态。
use super::*;
impl EditorWorkbench {
    pub(super) fn render_workbench_content(&mut self, ctx: &mut UIRenderContext) {
        if self.game_exclusive {
            let rect = Rect::new(0., 0., self.size.0, self.size.1);
            self.with_game_canvas_mut(|canvas| {
                panels::configure_scene_canvas(canvas, rect);
                Component::render(canvas, ctx);
            });
            return;
        }
        let mut timing = timing::begin("render");
        self.synchronize_document_tabs();
        self.reconcile_resource_documents();
        self.synchronize_file_inspector();
        self.ensure_visible_terminal_started();
        timing.checkpoint("reconcile");
        let colors = theme::editor_colors(&ctx.theme);
        let mut surface = StyledSurface::from_rect(Rect::new(0.0, 0.0, self.size.0, self.size.1))
            .style(
                StyleProps::new()
                    .size(self.size.0, self.size.1)
                    .background(colors.root),
            );
        Component::render(&mut surface, ctx);
        if self.mode == WorkbenchMode::Main {
            self.draw_menu_bar_base(ctx, self.menu_bar_rect());
            self.layout_window_chrome();
            if self.profile.custom_window_chrome {
                Component::render(&mut self.window_chrome, ctx);
                self.draw_titlebar_commands(ctx);
            }
            self.draw_toolbar(ctx, self.toolbar_rect());
            self.draw_sidebar_toolbar(ctx);
            self.draw_workspace_tabs(ctx);
        }
        timing.checkpoint("chrome");
        self.dock_layout.render(ctx);
        self.draw_document_toolbar(ctx);
        timing.checkpoint("dock");
        self.draw_project_file_tooltip(ctx);
        self.draw_ai_composer_overlay(ctx);
        // 显式ChatScope已绑定单视图；普通root才补绘本宿主可见的中央Chat。
        if self.read_state(|state| state.routed_chat_editor.is_none()) {
            for (key, _) in self.dock_layout.get_active_panel_rects() {
                if key.starts_with("chat:")
                    && let Some(scope) = self.begin_chat_scope(&key)
                {
                    self.draw_ai_composer_overlay(ctx);
                    self.end_chat_scope(scope);
                }
            }
        }
        if self.mode == WorkbenchMode::Main {
            self.draw_status_bar(ctx, self.status_bar_rect());
            self.draw_menu_overlay(ctx);
            self.draw_toolbar_tooltip(ctx);
            self.draw_sidebar_tooltip(ctx);
        }
        self.draw_context_menu(ctx);
        Component::render(&mut self.command_palette, ctx);
        Component::render(&mut self.picker, ctx);
        self.refresh_asset_picker_catalog();
        Component::render(&mut self.asset_picker, ctx);
        Component::render(&mut self.prompt_dialog, ctx);
        Component::render(&mut self.document_close_dialog, ctx);
        timing.checkpoint("overlays");
    }
}
