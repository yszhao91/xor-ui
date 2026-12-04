//! 标题栏组合只管理菜单/拖动/窗口控制的几何边界，原生操作归宿主。
use super::super::*;
impl EditorWorkbench {
    /// 原生宿主同步窗口状态，UI 不猜测最大化是否已被操作系统接受。
    pub fn set_window_maximized(&mut self, maximized: bool) {
        self.window_chrome.set_maximized(maximized);
    }
    pub(in crate::editor::workbench) fn layout_window_chrome(&mut self) {
        if !self.profile.custom_window_chrome || self.mode != WorkbenchMode::Main {
            return;
        }
        let end = self.profile.brand_width.max(0.0) + self.menu.content_width();
        self.window_chrome.set_bounds(self.menu_bar_rect(), end);
        self.window_chrome
            .update_transform(&self.transform.world_transform);
        if self.profile.compact_shell {
            let width = (self.size.0 - crate::WindowChrome::CONTROLS_WIDTH - end - 16.0).max(0.0);
            let items = if width >= 240.0 {
                vec![
                    ToolbarItem::button(
                        "titlebar/search",
                        self.workspace_caption(),
                        (width - 112.0).min(320.0),
                    )
                    .icon(crate::SemanticIcon::Search)
                    .tooltip(t("editor.command_palette")),
                    ToolbarItem::icon_button(
                        "window/toggle_primary_sidebar",
                        crate::SemanticIcon::SidebarLeft,
                        28.0,
                    )
                    .placement(ToolbarItemPlacement::End)
                    .tooltip(t("layout.primary_sidebar")),
                    ToolbarItem::icon_button(
                        "window/toggle_panel",
                        crate::SemanticIcon::PanelBottom,
                        28.0,
                    )
                    .placement(ToolbarItemPlacement::End)
                    .tooltip(t("layout.panel")),
                    ToolbarItem::icon_button(
                        "window/toggle_secondary_sidebar",
                        crate::SemanticIcon::SidebarRight,
                        28.0,
                    )
                    .placement(ToolbarItemPlacement::End)
                    .tooltip(t("layout.secondary_sidebar")),
                ]
            } else if width >= 64.0 {
                vec![
                    ToolbarItem::icon_button("titlebar/search", crate::SemanticIcon::Search, 28.0)
                        .tooltip(t("editor.command_palette")),
                    ToolbarItem::icon_button(
                        "window/toggle_panel",
                        crate::SemanticIcon::PanelBottom,
                        28.0,
                    )
                    .placement(ToolbarItemPlacement::End)
                    .tooltip(t("layout.panel")),
                ]
            } else {
                Vec::new()
            };
            self.titlebar_commands.items = items;
            self.titlebar_commands.config.appearance = crate::general::ToolbarAppearance::Quiet;
            self.titlebar_commands.config.show_surface = false;
            self.titlebar_commands.config.padding_x = 2.0;
            self.titlebar_commands.config.gap = 4.0;
            self.titlebar_commands.config.button_height = 26.0;
            self.titlebar_commands
                .transform
                .set_position(end + 8.0, 4.0);
            self.titlebar_commands.size = (width, 27.0);
            self.titlebar_commands
                .update_transform(&self.transform.world_transform);
        }
    }
    pub(in crate::editor::workbench) fn draw_titlebar_commands(
        &mut self,
        ctx: &mut UIRenderContext,
    ) {
        if self.profile.compact_shell {
            if let Some(rect) = self.titlebar_commands.item_rect("titlebar/search")
                && rect.width >= 100.0
            {
                let (x, y) = self
                    .titlebar_commands
                    .transform
                    .local_transform
                    .translation();
                let rect = Rect::new(x + rect.x, y + rect.y, rect.width, rect.height);
                ctx.fill_rounded_rect(
                    rect,
                    rect.width,
                    rect.height,
                    5.0,
                    ctx.theme.colors.component_hover,
                );
            }
            Component::render(&mut self.titlebar_commands, ctx);
        }
    }
    pub(in crate::editor::workbench) fn dispatch_window_chrome(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if !self.profile.custom_window_chrome || self.mode != WorkbenchMode::Main {
            return EventPropagation::Continue;
        }
        self.layout_window_chrome();
        if self.profile.compact_shell {
            let result = Component::handle_event(&mut self.titlebar_commands, ctx, event);
            if let Some(key) = self.titlebar_commands.take_clicked_key() {
                if key == "titlebar/search" {
                    self.open_command_picker(ctx);
                } else {
                    self.apply_region_command(ctx, &key);
                }
                ctx.request_redraw();
            }
            if result == EventPropagation::Stop {
                self.window_chrome.clear_hover_state(ctx);
                return result;
            }
        }
        Component::handle_event(&mut self.window_chrome, ctx, event)
    }
    pub(in crate::editor::workbench) fn draw_titlebar_tooltip(
        &mut self,
        ctx: &mut UIRenderContext,
    ) {
        if self.visible_menu_open() || self.context_menu.is_open() {
            return;
        }
        let Some(key) = self.titlebar_commands.hovered_key() else {
            return;
        };
        let Some(item) = self
            .titlebar_commands
            .items
            .iter()
            .find(|item| item.key == key)
        else {
            return;
        };
        let Some(rect) = self.titlebar_commands.item_rect(key) else {
            return;
        };
        let (x, y) = self
            .titlebar_commands
            .transform
            .local_to_world(rect.x + rect.width / 2.0, rect.bottom() + 4.0);
        let mut tooltip = Tooltip::new("", item.tooltip.clone().unwrap_or_default())
            .show_trigger(false)
            .placement(TooltipPlacement::Bottom)
            .position(x, y);
        tooltip.set_open(true);
        Component::render(&mut tooltip, ctx);
    }
}
