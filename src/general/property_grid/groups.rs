//! 组件内按用途折叠的展示分组；分组只管显示，不改变作者属性身份。
use super::*;

/// 可选的属性展示元数据，旧文档省略时保留原平铺布局。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PropertyGridGroup {
    pub id: String,
    pub title: String,
    pub initially_expanded: bool,
}
impl PropertyGridGroup {
    pub fn new(id: impl Into<String>, title: impl Into<String>, initially_expanded: bool) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            initially_expanded,
        }
    }
}

impl PropertyGrid {
    fn group_state_key(&self, section: usize, item: usize) -> Option<(String, String)> {
        let component = self.sections.get(section)?;
        let group = component.items.get(item)?.group.as_ref()?;
        Some((component.key.clone(), group.id.clone()))
    }
    pub(super) fn group_expanded(&self, section: usize, item: usize) -> bool {
        // 搜索直接展开命中项，不改变用户原来的折叠选择。
        if !self.query.trim().is_empty() {
            return true;
        }
        self.group_state_key(section, item)
            .and_then(|key| self.group_expansion.get(&key).copied())
            .unwrap_or_else(|| {
                self.sections[section].items[item]
                    .group
                    .as_ref()
                    .is_some_and(|group| group.initially_expanded)
            })
    }
    pub(super) fn toggle_group(&mut self, section: usize, item: usize) -> EventPropagation {
        let Some(key) = self.group_state_key(section, item) else {
            return EventPropagation::Continue;
        };
        self.group_expansion
            .insert(key, !self.group_expanded(section, item));
        self.clamp_scroll();
        EventPropagation::Stop
    }
    /// 显式定位字段时展开展示分组，不写作者数据。
    pub(crate) fn reveal_property_group(&mut self, key: &str) {
        let state = self.sections.iter().enumerate().find_map(|(s, section)| {
            section
                .items
                .iter()
                .enumerate()
                .find(|(_, item)| item.key == key)
                .and_then(|(i, _)| self.group_state_key(s, i))
        });
        if let Some(state) = state {
            self.group_expansion.insert(state, true);
        }
    }
    pub(super) fn append_component_rows(
        &self,
        section_index: usize,
        y: &mut f32,
        width: f32,
        rows: &mut Vec<PropertyGridRow>,
    ) {
        let section = &self.sections[section_index];
        let visible: Vec<_> = section
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| self.item_matches_query(section, item))
            .collect();
        // 常用项先展示；同组的非连续字段收敛在同一个标题下，原item索引不重新编号。
        for &(index, item) in &visible {
            if item.group.is_none() {
                self.append_item_row(section_index, index, y, width, rows);
            }
        }
        let mut seen = std::collections::HashSet::new();
        for &(index, item) in &visible {
            let Some(group) = &item.group else {
                continue;
            };
            if !seen.insert(&group.id) {
                continue;
            }
            let rect = Rect::new(
                self.config.padding_x,
                *y,
                width,
                self.config.section_header_height,
            );
            rows.push(PropertyGridRow {
                target: PropertyGridTarget::Group(section_index, index),
                rect,
                label_rect: None,
                field_rect: None,
            });
            *y += rect.height;
            if self.group_expanded(section_index, index) {
                for &(index, item) in &visible {
                    if item
                        .group
                        .as_ref()
                        .is_some_and(|other| other.id == group.id)
                    {
                        self.append_item_row(section_index, index, y, width, rows);
                    }
                }
            }
        }
    }
    fn append_item_row(
        &self,
        section: usize,
        index: usize,
        y: &mut f32,
        width: f32,
        rows: &mut Vec<PropertyGridRow>,
    ) {
        let (rect, label, field) = if self.settings.is_some() {
            let has_description = self
                .settings
                .as_ref()
                .and_then(|s| s.descriptions.get(&self.sections[section].items[index].key))
                .is_some_and(|s| !s.is_empty());
            super::settings::item_geometry(self.config.padding_x, *y, width, has_description)
        } else {
            item_rects(&self.config, self.config.padding_x, *y, width)
        };
        rows.push(PropertyGridRow {
            target: PropertyGridTarget::Item(section, index),
            rect,
            label_rect: Some(label),
            field_rect: Some(field),
        });
        *y += rect.height;
    }
    /// 宿主重建行投影时保存展示折叠状态，不产生作者历史或序列化字段值。
    pub(crate) fn group_expansion(&self) -> std::collections::HashMap<(String, String), bool> {
        self.group_expansion.clone()
    }
    pub(crate) fn restore_group_expansion(
        &mut self,
        state: std::collections::HashMap<(String, String), bool>,
    ) {
        self.group_expansion = state;
        self.clamp_scroll();
    }
}

pub(super) fn render_group_header(
    ctx: &mut UIRenderContext,
    rect: Rect,
    group: &PropertyGridGroup,
    expanded: bool,
) {
    let colors = ctx.theme.colors.clone();
    ctx.fill_rounded_rect(rect, rect.width, rect.height, 3.0, colors.bg_base);
    ctx.draw_semantic_icon(
        if expanded {
            SemanticIcon::ChevronDown
        } else {
            SemanticIcon::ChevronRight
        },
        Point::new(rect.x + 8.0, rect.y + 10.0),
        12.0,
        colors.text_secondary,
    );
    let label =
        crate::core::text_fit::fit_text(ctx, &group.title, (rect.width - 40.0).max(0.0), 12.0);
    ctx.draw_text(
        &label,
        Point::new(rect.x + 28.0, rect.y + rect.height / 2.0),
        TextAlign::Left,
        TextBaseline::Middle,
        colors.text_secondary,
        12.0,
    );
}
