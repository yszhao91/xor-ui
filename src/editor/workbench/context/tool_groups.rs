//! 工具组菜单只提出原设置事务；成功快照才改变原工具栏。
use super::*;
use crate::{ToolGroupStyleChange, ToolbarGroupStyle};

mod ribbon;
const ICONS: &str = "workbench/tool-group-style/icons-only/";
const TEXT: &str = "workbench/tool-group-style/icon-and-text/";

impl EditorWorkbench {
    pub(super) fn open_tool_group_menu(
        &mut self,
        local: Point,
        world: Option<Point>,
        target: &WorkbenchContextTarget,
    ) -> bool {
        let group = match target {
            WorkbenchContextTarget::Panel(key) if key == "tools" => world
                .and_then(|point| self.tool_group_at(point))
                .filter(|group| group.stable_id)
                .map(|group| (group.id, group.style)),
            WorkbenchContextTarget::RibbonGroup(id) => {
                self.ribbon_group_style(id).map(|style| (id.clone(), style))
            }
            _ => None,
        };
        let Some((id, style)) = group else {
            return false;
        };
        self.open_host_context_menu(
            local,
            vec![
                ContextMenuItem::new(format!("{ICONS}{id}"), t("workspace.tool_icons_only"))
                    .checked(style == ToolbarGroupStyle::IconsOnly),
                ContextMenuItem::new(format!("{TEXT}{id}"), t("workspace.tool_icon_and_text"))
                    .checked(style == ToolbarGroupStyle::IconAndText),
            ],
        );
        true
    }

    pub(super) fn handle_tool_group_menu(
        &mut self,
        ctx: &mut EventCtx,
        key: &str,
        target: &WorkbenchContextTarget,
    ) -> bool {
        let change = if let Some(id) = key.strip_prefix(ICONS) {
            ToolGroupStyleChange {
                group_id: id.into(),
                style: ToolbarGroupStyle::IconsOnly,
            }
        } else if let Some(id) = key.strip_prefix(TEXT) {
            ToolGroupStyleChange {
                group_id: id.into(),
                style: ToolbarGroupStyle::IconAndText,
            }
        } else {
            return false;
        };
        // 菜单打开期间贡献消失或原宿主隐藏时，不能替旧目标写入偏好。
        let change = match target {
            WorkbenchContextTarget::Panel(key) if key == "tools" => {
                let visible = self
                    .dock_layout
                    .get_active_panel_rects()
                    .iter()
                    .any(|(key, _)| key == "tools");
                if visible && self.request_tool_group_style(&change.group_id, change.style) {
                    self.take_tool_group_style_change()
                } else {
                    None
                }
            }
            WorkbenchContextTarget::RibbonGroup(id)
                if *id == change.group_id && self.ribbon_group_style(id).is_some() =>
            {
                Some(change)
            }
            _ => None,
        };
        if let Some(change) = change {
            self.submit_tool_group_style_change(ctx, change);
        }
        true
    }

    fn submit_tool_group_style_change(&self, ctx: &mut EventCtx, change: ToolGroupStyleChange) {
        let candidate =
            self.read_state(|state| state.editor_settings.with_tool_group_style(&change));
        let payload = candidate
            .and_then(|model| serde_json::to_string(&model).map_err(|error| error.to_string()));
        match payload {
            Ok(payload) => self.queue_host_command(
                EditorWorkbenchCommand::new("settings/apply").with_payload(payload),
            ),
            Err(error) => self.push_log_entry(EditorConsoleEntry::new(
                "Settings",
                error,
                EditorConsoleLevel::Error,
            )),
        }
        ctx.request_redraw();
    }
}

#[cfg(test)]
mod audit_tests;
#[cfg(test)]
mod ribbon_entry_tests;
#[cfg(test)]
mod tests;
