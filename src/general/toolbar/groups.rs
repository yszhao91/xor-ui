//! 按原GroupLabel一次解析组风格；成员没有独立风格，不复制命令作者。
use super::{ToolbarItem, ToolbarItemKind, ToolbarItemPlacement};
use std::ops::Range;

/// 每个工具组选择一种呈现，默认保持原图标加文字。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ToolbarGroupStyle {
    #[default]
    IconAndText,
    IconsOnly,
}

/// 原GroupLabel的可选组配置，ID不使用翻译后的标题。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolbarGroupPresentation {
    pub id: String,
    pub style: ToolbarGroupStyle,
}

/// 名称/图标不齐时整组回到图文，不能在纯图标组里混入无名或任意替代图标。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolbarGroupFallback {
    MissingIcon,
    MissingName,
}

/// 由同一原条目切片派生的有界组，不持有按钮或领域状态副本。
pub(super) struct ResolvedToolbarGroup {
    pub header: Option<usize>,
    pub members: Range<usize>,
    pub style: ToolbarGroupStyle,
    pub fallback: Option<ToolbarGroupFallback>,
}

pub(super) fn resolve_groups(
    items: &[ToolbarItem],
    presentation: impl Fn(&ToolbarItem) -> ToolbarGroupStyle,
) -> Vec<ResolvedToolbarGroup> {
    let mut groups = Vec::new();
    let mut header = None;
    let mut first = 0;
    let mut placement = ToolbarItemPlacement::Start;
    let mut requested = ToolbarGroupStyle::IconAndText;
    for index in 0..=items.len() {
        let next = items.get(index);
        let boundary = next.is_none_or(|item| {
            matches!(
                item.kind,
                ToolbarItemKind::GroupLabel | ToolbarItemKind::Separator
            ) || item.placement != placement
        });
        if !boundary {
            continue;
        }
        if first < index || header.is_some() {
            groups.push(resolve_group(items, header, first..index, requested));
        }
        match next {
            Some(item) if item.kind == ToolbarItemKind::GroupLabel => {
                header = Some(index);
                placement = item.placement;
                requested = presentation(item);
                first = index + 1;
            }
            Some(item) if item.kind == ToolbarItemKind::Separator => {
                header = None;
                placement = item.placement;
                requested = ToolbarGroupStyle::IconAndText;
                first = index + 1;
            }
            Some(item) => {
                header = None;
                placement = item.placement;
                requested = ToolbarGroupStyle::IconAndText;
                first = index;
            }
            None => {}
        }
    }
    groups
}

fn resolve_group(
    items: &[ToolbarItem],
    header: Option<usize>,
    members: Range<usize>,
    requested: ToolbarGroupStyle,
) -> ResolvedToolbarGroup {
    let fallback = if requested == ToolbarGroupStyle::IconsOnly {
        items[members.clone()].iter().find_map(|item| {
            // 问号只表示未知，不是该动作的准确图标；沿原资格整组回退。
            if matches!(item.icon_key(), None | Some("fallback")) {
                Some(ToolbarGroupFallback::MissingIcon)
            } else if item.label.trim().is_empty()
                && item
                    .tooltip
                    .as_deref()
                    .is_none_or(|text| text.trim().is_empty())
            {
                Some(ToolbarGroupFallback::MissingName)
            } else {
                None
            }
        })
    } else {
        None
    };
    ResolvedToolbarGroup {
        header,
        members,
        style: if fallback.is_some() {
            ToolbarGroupStyle::IconAndText
        } else {
            requested
        },
        fallback,
    }
}

impl super::Toolbar {
    pub(super) fn resolved_groups(&self) -> Vec<ResolvedToolbarGroup> {
        resolve_groups(&self.items, |item| {
            item.group_presentation
                .as_ref()
                .map_or(ToolbarGroupStyle::IconAndText, |group| group.style)
        })
    }
    pub(super) fn group_styles(&self) -> Vec<ToolbarGroupStyle> {
        Self::styles_for_items(&self.items)
    }
    pub(super) fn presented_width(item: &ToolbarItem, style: ToolbarGroupStyle) -> f32 {
        if style == ToolbarGroupStyle::IconsOnly
            && !item.placement.is_context()
            && !matches!(
                item.kind,
                ToolbarItemKind::GroupLabel | ToolbarItemKind::Separator
            )
        {
            28.0
        } else {
            Self::item_width(item)
        }
    }
    /// 未使用替代图标掩盖的组资格，供宿主诊断或插件作者修正。
    pub fn group_fallbacks(&self) -> Vec<(String, ToolbarGroupFallback)> {
        self.resolved_groups()
            .into_iter()
            .filter_map(|group| {
                Some((
                    self.items[group.header?]
                        .group_presentation
                        .as_ref()?
                        .id
                        .clone(),
                    group.fallback?,
                ))
            })
            .collect()
    }
    pub(super) fn styles_for_items(items: &[ToolbarItem]) -> Vec<ToolbarGroupStyle> {
        let mut styles = vec![ToolbarGroupStyle::IconAndText; items.len()];
        for group in resolve_groups(items, |item| {
            item.group_presentation
                .as_ref()
                .map_or(ToolbarGroupStyle::IconAndText, |g| g.style)
        }) {
            styles[group.members].fill(group.style);
        }
        styles
    }
    /// 响应式宿主读取同一组资格后的宽度，不能用另一套字符/按钮预算覆盖组风格。
    pub fn project_group_widths(items: &mut [ToolbarItem]) {
        let styles = Self::styles_for_items(items);
        for (index, item) in items.iter_mut().enumerate() {
            if styles[index] == ToolbarGroupStyle::IconsOnly && !item.placement.is_context() {
                item.width = Self::presented_width(item, styles[index]);
            }
        }
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod fallback_runtime_tests;
