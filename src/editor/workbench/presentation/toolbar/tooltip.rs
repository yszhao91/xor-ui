//! 原Toolbar的世界命中槽与完整提示；窄文档工具带仍消费同一条目。
use super::super::super::*;

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn toolbar_item_rect(&self, key: &str) -> Option<Rect> {
        let local = self.toolbar.item_rect(key)?;
        let (left, top) = self.toolbar.transform.local_to_world(local.x, local.y);
        let (right, bottom) = self
            .toolbar
            .transform
            .local_to_world(local.right(), local.bottom());
        Some(Rect::new(left, top, right - left, bottom - top))
    }

    pub(in crate::editor::workbench) fn draw_toolbar_tooltip(&mut self, ctx: &mut UIRenderContext) {
        if self.profile.compact_shell {
            self.draw_titlebar_tooltip(ctx);
            if self.presented_toolbar_rect().height <= 0.0 {
                return;
            }
        }
        let Some(key) = (if self.profile.compact_shell {
            self.toolbar.tooltip_key()
        } else {
            self.toolbar.hovered_key()
        }) else {
            return;
        };
        let Some(item_rect) = self.toolbar_item_rect(key) else {
            return;
        };
        // 工具栏模型已经完成宿主文案、本地化和上下文工具装配；直接读取最终
        // 条目可保证编辑模式与插件贡献工具不会退化为内部 key。
        let title = self
            .toolbar
            .items
            .iter()
            .find(|item| item.key == key)
            .map(|item| {
                item.tooltip
                    .clone()
                    .filter(|value| !value.is_empty())
                    .unwrap_or_else(|| item.label.clone())
            })
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| key.to_string());
        let mut overlay = Tooltip::new("", title)
            .multiline(360.0, 8)
            .trigger(TooltipTrigger::Hover)
            .show_trigger(false)
            .placement(TooltipPlacement::Bottom)
            .position(
                item_rect.x + item_rect.width * 0.5,
                item_rect.bottom() + 4.0,
            );
        overlay.set_open(true);
        Component::render(&mut overlay, ctx);
    }
}
