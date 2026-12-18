//! 最左侧功能 Tab 投影原 Dock 标签；选择只显示/激活原容器，不复制会话。
use super::super::super::*;
use crate::navigation::CommandPaletteItem;
mod catalog;
#[cfg(test)]
mod tests;

impl EditorWorkbench {
    pub(super) fn layout_sidebar_tabs(&mut self, rect: Rect) {
        if self.profile.sidebar_panel_keys.is_empty() {
            return;
        }
        let tabs = self.sidebar_panel_tabs();
        let keys = tabs.iter().map(|tab| tab.key.clone()).collect::<Vec<_>>();
        if keys != self.sidebar_tabs_keys {
            let mut items = tabs
                .iter()
                .map(|tab| {
                    let short = t(match tab.key.as_str() {
                        "explorer" => "editor.project.explorer",
                        "hierarchy" => "sidebar.hierarchy",
                        "tools" => "workspace.tools",
                        "project" => "sidebar.project",
                        "ai_assistant" => "sidebar.ai",
                        "console" => "editor.console",
                        "output_log" => "sidebar.logs",
                        _ => "",
                    });
                    let label = if short.is_empty() {
                        tab.label.clone()
                    } else {
                        short
                    };
                    let item = ToolbarItem::toggle(
                        format!("sidebar/panel/{}", tab.key),
                        if self.profile.compact_shell {
                            String::new()
                        } else {
                            label
                        },
                        52.0,
                    )
                    .tooltip(&tab.label);
                    if let Some(icon) = Self::dock_panel_icon(&tab.key)
                        .or_else(|| tab.icon.as_deref().and_then(crate::SemanticIcon::from_key))
                    {
                        item.icon(icon)
                    } else if let Some(key) = tab
                        .icon
                        .as_deref()
                        .filter(|key| crate::icon_key_exists(key))
                    {
                        // 原Dock与文件主题已贡献完整资源键；侧栏不能把它降为问号。
                        item.with_icon_key(key)
                    } else {
                        item.icon(crate::SemanticIcon::Fallback)
                    }
                })
                .collect::<Vec<_>>();
            items.push(
                ToolbarItem::button(
                    "sidebar/more",
                    if self.profile.compact_shell {
                        String::new()
                    } else {
                        t("toolbar.more")
                    },
                    52.0,
                )
                .icon(crate::SemanticIcon::More)
                .tooltip(t("toolbar.more_hint")),
            );
            self.sidebar_tabs.set_items(items);
            self.sidebar_tabs.set_footer_items(
                self.profile
                    .sidebar_settings_command
                    .map(|_| {
                        ToolbarItem::button(
                            "sidebar/settings",
                            if self.profile.compact_shell {
                                String::new()
                            } else {
                                t("editor.editor_settings")
                            },
                            52.0,
                        )
                        .icon(crate::SemanticIcon::Settings)
                        .tooltip(t("editor.editor_settings"))
                    })
                    .into_iter()
                    .collect(),
            );
            self.sidebar_tabs.set_compact(self.profile.compact_shell);
            self.sidebar_tabs_keys = keys;
        }
        let active = self
            .dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find(|(key, _)| {
                self.sidebar_tabs_keys.contains(key)
                    && self.view_region(key) == workspace::view_regions::ViewRegion::PrimarySidebar
            })
            .map(|(key, _)| format!("sidebar/panel/{key}"));
        self.sidebar_tabs.select(active.as_deref());
        for key in &self.sidebar_tabs_keys {
            self.sidebar_tabs.set_item_disabled(
                &format!("sidebar/panel/{key}"),
                self.sidebar_detached_keys.contains(key),
            );
        }
        self.sidebar_tabs.set_bounds(rect);
        self.sidebar_tabs
            .update_transform(&self.transform.world_transform);
    }
    pub(in crate::editor::workbench) fn activate_sidebar_panel(&mut self, key: &str) -> bool {
        if self.mode != WorkbenchMode::Main
            || self.profile.sidebar_panel_keys.is_empty()
            || self.sidebar_detached_keys.contains(key)
        {
            return false;
        }
        if key == "project"
            && self.profile.persistent_toolbar()
            && self.read_state(|s| s.project_browser.enabled)
        {
            self.show_asset_catalog(false);
            return true;
        }
        self.show_panel_raw(key);
        self.dock_layout.activate_tab_by_key(key);
        self.dock_layout.layout();
        self.layout_sidebar_tabs(self.sidebar_rect());
        true
    }
    pub(super) fn dispatch_sidebar_tabs(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let rect = self.sidebar_rect();
        if rect.width <= 0.0 {
            return EventPropagation::Continue;
        }
        self.layout_sidebar_tabs(rect);
        let result = Component::handle_event(&mut self.sidebar_tabs, ctx, event);
        if let Some(key) = self.sidebar_tabs.take_invoked_action() {
            if let Some(key) = key.strip_prefix("sidebar/panel/") {
                let already_active = self.profile.compact_shell
                    && self
                        .dock_layout
                        .get_active_panel_rects()
                        .iter()
                        .any(|(active, _)| {
                            active == key
                                && self.view_region(key)
                                    == workspace::view_regions::ViewRegion::PrimarySidebar
                        });
                if already_active {
                    self.apply_region_command(ctx, "window/toggle_primary_sidebar");
                } else if key == "terminal" && self.profile.terminal_enabled {
                    self.open_terminal(ctx);
                } else {
                    self.activate_sidebar_panel(key);
                }
            } else if key == "sidebar/settings" {
                if let Some(command) = self.profile.sidebar_settings_command {
                    self.apply_menu_result(ctx, Some(command.into()), None);
                }
            } else if key == "sidebar/more" {
                let items = self
                    .sidebar_panel_tabs()
                    .into_iter()
                    .map(|tab| {
                        CommandPaletteItem::new(format!("window/show/{}", tab.key), tab.label)
                            .group(t("sidebar.functions"))
                    })
                    .collect();
                self.command_palette.set_items(items);
                self.command_palette.set_query("");
                self.command_palette.open();
                self.command_palette.reconcile_runtime_state(ctx);
                self.sidebar_tabs.clear_hover_state(ctx);
            }
            ctx.request_redraw();
        }
        result
    }
    pub(super) fn draw_sidebar_tabs_tooltip(&mut self, ctx: &mut UIRenderContext) {
        let Some((item, rect)) = self.sidebar_tabs.hovered_item() else {
            return;
        };
        super::sidebar::render_sidebar_tooltip(ctx, item.tooltip.unwrap_or(item.label), rect);
    }
}
