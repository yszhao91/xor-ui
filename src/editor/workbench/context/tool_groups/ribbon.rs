//! 宽Ribbon只借当前最终原Toolbar组和矩形；不持有第二目录、位置或样式状态。
use super::*;
use crate::{ToolbarAppearance, ToolbarGroupPresentation, ToolbarItemKind};

impl EditorWorkbench {
    /// 只查询原已发布的最终投影；隐藏或等待重投影时拒绝使用旧标题。
    fn find_visible_ribbon_group<R>(
        &self,
        mut select: impl FnMut(&ToolbarGroupPresentation, Rect) -> Option<R>,
    ) -> Option<R> {
        if !self.host_published
            || self.mode != WorkbenchMode::Main
            || self.profile.compact_shell
            || !self.profile.grouped_toolbar
            || self.toolbar.config.appearance != ToolbarAppearance::Ribbon
        {
            return None;
        }
        let toolbar = self.toolbar_rect();
        if toolbar.width <= 0.0
            || toolbar.height <= 0.0
            || self.toolbar_layout_key != Self::presentation_rect_key(toolbar)
            || !self.read_state(|state| {
                self.toolbar_model_key == presentation::ToolbarModelKey::capture(toolbar, state)
            })
        {
            return None;
        }
        let clip = self
            .transform
            .local_rect_to_world(toolbar)
            .intersection(self.transform.local_rect_to_world(self.local_bounds()));
        if clip.width <= 0.0 || clip.height <= 0.0 {
            return None;
        }
        let groups = self.tool_groups();
        self.toolbar
            .layout_items()
            .into_iter()
            .find_map(|(index, rect)| {
                let item = self.toolbar.items.get(index)?;
                if item.kind != ToolbarItemKind::GroupLabel
                    || rect.width <= 0.0
                    || rect.height <= 0.0
                {
                    return None;
                }
                let group = item.group_presentation.as_ref()?;
                // 原贡献目录可证明显式ID；不在Shelf的内置组仍以最终声明为源。
                // 旧无ID贡献的legacy显示名不得据此获得持久化资格。
                let stable = groups
                    .iter()
                    .find(|known| known.id == group.id)
                    .map_or(!group.id.starts_with("legacy:"), |known| known.stable_id);
                if group.id.trim().is_empty() || !stable {
                    return None;
                }
                let visible = self
                    .toolbar
                    .transform
                    .local_rect_to_world(rect)
                    .intersection(clip);
                if visible.width <= 0.0 || visible.height <= 0.0 {
                    return None;
                }
                select(group, visible)
            })
    }

    pub(in crate::editor::workbench::context) fn ribbon_group_at(
        &self,
        local: Point,
    ) -> Option<String> {
        let (x, y) = self.transform.local_to_world(local.x, local.y);
        let world = Point::new(x, y);
        self.find_visible_ribbon_group(|group, rect| rect.contains(world).then(|| group.id.clone()))
    }

    pub(super) fn ribbon_group_style(&self, id: &str) -> Option<ToolbarGroupStyle> {
        self.find_visible_ribbon_group(|group, _| (group.id == id).then_some(group.style))
    }
}
