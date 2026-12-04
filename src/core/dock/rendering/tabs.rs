//! Dock 标题统一几何；图标与关闭按钮均纳入命中宽度。
use super::super::*;

#[cfg(test)]
#[path = "tabs/tests.rs"]
mod tests;

impl DockLayout {
    pub(super) fn tab_icon_key(tab: &PanelTab) -> Option<&str> {
        tab.icon
            .as_deref()
            .filter(|key| crate::icon_key_exists(key))
    }
    fn tab_width(tab: &PanelTab, show_close: bool) -> f32 {
        let close_width = if show_close && tab.closable {
            22.0
        } else {
            0.0
        };
        // 中文宽字符不能按 UTF-8 字节数计宽，否则面板标签被无谓撑大。
        let label_width: f32 = tab
            .label
            .chars()
            .map(|ch| if ch.is_ascii() { 7.0 } else { 13.0 })
            .sum();
        label_width
            + 24.0
            + close_width
            + if Self::tab_icon_key(tab).is_some() {
                20.0
            } else {
                0.0
            }
    }

    pub(in crate::core::dock) fn tab_layouts(
        tabs: &[PanelTab],
        rect: Rect,
        allow_last: bool,
    ) -> Vec<DockTabLayout> {
        let show_close = tabs.len() > 1 || allow_last;
        let mut layouts = Vec::with_capacity(tabs.len());
        let mut tab_x = rect.x + DOCK_TAB_GAP;
        let natural_width: f32 = tabs
            .iter()
            .map(|tab| Self::tab_width(tab, show_close))
            .sum();
        let available = (rect.width - DOCK_TAB_GAP * (tabs.len() + 1) as f32).max(0.0);
        let width_scale = (available / natural_width.max(1.0)).min(1.0);

        for (index, tab) in tabs.iter().enumerate() {
            let tab_width = Self::tab_width(tab, show_close) * width_scale;
            let tab_rect = Rect::new(tab_x, rect.y, tab_width, DOCK_TAB_BAR_HEIGHT);
            let close_rect = if show_close && tab.closable && tab_width >= 64.0 {
                Some(Rect::new(
                    tab_rect.right() - DOCK_TAB_CLOSE_SIZE - 8.0,
                    rect.y + (DOCK_TAB_BAR_HEIGHT - DOCK_TAB_CLOSE_SIZE) / 2.0,
                    DOCK_TAB_CLOSE_SIZE,
                    DOCK_TAB_CLOSE_SIZE,
                ))
            } else {
                None
            };

            layouts.push(DockTabLayout {
                index,
                tab_rect,
                close_rect,
            });
            tab_x += tab_width + DOCK_TAB_GAP;
        }

        layouts
    }

    pub(super) fn fitted_tab_label(ctx: &UIRenderContext, label: &str, width: f32) -> String {
        crate::core::text_fit::fit_text(ctx, label, width.max(0.0), 13.0)
    }
}
