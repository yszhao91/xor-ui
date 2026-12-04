//! 名称和提示独立于可见标签；这里只提供原生UI语义，不冒充平台屏幕阅读器桥。
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolbarActionRole {
    Button,
    Toggle,
    MenuButton,
}
pub struct ToolbarActionSemantics<'a> {
    pub key: &'a str,
    pub name: &'a str,
    pub tooltip: &'a str,
    pub role: ToolbarActionRole,
    pub disabled: bool,
    pub checked: Option<bool>,
}
impl ToolbarItem {
    pub fn accessible_name(&self) -> &str {
        if self.label.trim().is_empty() {
            self.tooltip.as_deref().unwrap_or("")
        } else {
            &self.label
        }
    }
    pub fn tooltip_text(&self) -> &str {
        self.tooltip
            .as_deref()
            .filter(|text| !text.is_empty())
            .unwrap_or_else(|| self.accessible_name())
    }
}
impl Toolbar {
    /// 读取同一动作的名称/状态，纯图标显示不清空这些信息。
    pub fn accessible_actions(&self) -> Vec<ToolbarActionSemantics<'_>> {
        self.items
            .iter()
            .filter_map(|item| {
                Some(ToolbarActionSemantics {
                    key: &item.key,
                    name: item.accessible_name(),
                    tooltip: item.tooltip_text(),
                    role: match item.kind {
                        ToolbarItemKind::Button => ToolbarActionRole::Button,
                        ToolbarItemKind::Toggle => ToolbarActionRole::Toggle,
                        ToolbarItemKind::GroupLabel if self.is_group_control(item) => {
                            ToolbarActionRole::Toggle
                        }
                        ToolbarItemKind::Dropdown => ToolbarActionRole::MenuButton,
                        _ => return None,
                    },
                    disabled: item.disabled,
                    checked: (item.kind == ToolbarItemKind::Toggle || self.is_group_control(item))
                        .then_some(item.active),
                })
            })
            .collect()
    }
    /// 仅暴露原控件此刻允许显示提示的动作；宿主不另存hover/focus表。
    pub fn tooltip_key(&self) -> Option<&str> {
        if !self.tooltips_allowed {
            return None;
        }
        self.hovered_key.as_deref().or_else(|| {
            self.focused_key
                .as_deref()
                .filter(|_| self.has_focus && self.keyboard_hint)
        })
    }
    pub(super) fn render_action_tooltip(&self, ctx: &mut UIRenderContext) {
        let key = self.tooltip_key();
        let Some(key) = key else {
            return;
        };
        let Some(item) = self.items.iter().find(|item| item.key == key) else {
            return;
        };
        let Some(rect) = self.item_rect(key) else {
            return;
        };
        if self
            .viewport
            .is_some_and(|viewport| rect.bottom() <= viewport.y || rect.y >= viewport.bottom())
        {
            return;
        }
        let title = item.tooltip_text();
        if title.is_empty() {
            return;
        }
        let mut tooltip = crate::Tooltip::new("", title)
            .multiline(360.0, 8)
            .show_trigger(false)
            .placement(crate::TooltipPlacement::Right)
            .position(rect.x, rect.y)
            .size(rect.width, rect.height);
        tooltip.set_open(true);
        tooltip.update_transform(&self.transform.world_transform);
        Component::render(&mut tooltip, ctx);
    }
}
