//! 工具组偏好只消费原设置投影；这里仅导出变更意图，不访问配置文件。
use super::*;
use crate::ToolbarGroupStyle;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ToolGroupStyleChange {
    pub group_id: String,
    pub style: ToolbarGroupStyle,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolGroupInfo {
    pub id: String,
    pub label: String,
    pub style: ToolbarGroupStyle,
    pub stable_id: bool,
    pub conflicting_defaults: bool,
}
impl CommandShelf {
    pub fn tool_groups(&self) -> Vec<ToolGroupInfo> {
        let mut groups = ToolGroupInfo::from_commands(&self.items);
        for group in &mut groups {
            if let Some(style) = self.group_styles.get(&group.id) {
                group.style = *style;
            }
        }
        groups
    }
    pub fn group_style(&self, id: &str) -> ToolbarGroupStyle {
        self.tool_groups()
            .into_iter()
            .find(|group| group.id == id)
            .map_or(ToolbarGroupStyle::IconAndText, |group| group.style)
    }
    /// 原EditorSettings成功发布后调用；不会反向产生另一条写盘意图。
    pub fn set_group_style(&mut self, id: impl Into<String>, style: ToolbarGroupStyle) -> bool {
        let id = id.into();
        if self.group_styles.get(&id) == Some(&style) {
            return false;
        }
        self.group_styles.insert(id, style);
        self.style_revision = self.style_revision.wrapping_add(1);
        true
    }
    /// 原设置整体发布的完整偏好快照；删掉配置后恢复贡献默认，只增加一次修订。
    pub fn set_group_styles(
        &mut self,
        styles: std::collections::BTreeMap<String, ToolbarGroupStyle>,
    ) -> bool {
        let styles = styles.into_iter().collect();
        if self.group_styles == styles {
            return false;
        }
        self.group_styles = styles;
        self.style_revision = self.style_revision.wrapping_add(1);
        true
    }
    /// 用户操作只请求原配置所有者更新；未知或只有旧显示名的组不能写长期偏好。
    pub fn request_group_style(&mut self, id: &str, style: ToolbarGroupStyle) -> bool {
        if !self
            .tool_groups()
            .iter()
            .any(|group| group.id == id && group.stable_id)
        {
            return false;
        }
        self.group_style_change
            .get_or_insert_with(|| ToolGroupStyleChange {
                group_id: id.into(),
                style,
            });
        true
    }
    pub fn take_group_style_change(&mut self) -> Option<ToolGroupStyleChange> {
        self.group_style_change.take()
    }
    pub fn style_revision(&self) -> u64 {
        self.style_revision
    }
    pub fn group_style_or(&self, id: &str, default: ToolbarGroupStyle) -> ToolbarGroupStyle {
        self.group_styles.get(id).copied().unwrap_or(default)
    }
    pub fn tool_group_at(&self, point: Point) -> Option<ToolGroupInfo> {
        let (x, y) = self.transform.world_to_local(point.x, point.y)?;
        let geometry::Hit::Group(id) = self.hit_at(Point::new(x, y), &self.shelf_layout())? else {
            return None;
        };
        self.tool_groups().into_iter().find(|group| group.id == id)
    }
}

impl ToolGroupInfo {
    /// 同源贡献的组默认配置，供Shelf/Ribbon共同投影，不依赖显示语言作持久ID。
    pub fn from_commands(items: &[CommandPaletteItem]) -> Vec<Self> {
        let mut groups: Vec<ToolGroupInfo> = Vec::new();
        let mut positions = std::collections::HashMap::new();
        for item in items {
            let id = item.group_key();
            if let Some(&index) = positions.get(&id) {
                let group: &mut ToolGroupInfo = &mut groups[index];
                if group.style != item.group_style {
                    group.conflicting_defaults = true;
                }
            } else {
                positions.insert(id.clone(), groups.len());
                groups.push(ToolGroupInfo {
                    id,
                    label: item.group.clone(),
                    style: item.group_style,
                    stable_id: item
                        .group_id
                        .as_ref()
                        .is_some_and(|id| !id.trim().is_empty()),
                    conflicting_defaults: false,
                });
            }
        }

        for group in &mut groups {
            if group.conflicting_defaults {
                group.style = ToolbarGroupStyle::IconAndText;
            }
        }
        groups
    }
}
