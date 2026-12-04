//! 属性行布局、过滤、滚动和可见范围命中测试。
use super::*;

impl PropertyGrid {
    pub(super) fn measure_height(
        sections: &[PropertyGridSection],
        config: &PropertyGridConfig,
    ) -> f32 {
        let mut height = config.padding_y * 2.0;
        for section in sections {
            height += config.section_header_height;
            if section.expanded {
                // 所有属性固定同行，不再通过虚构320px宽度逐项预测向量换行。
                height += section.items.len() as f32 * config.row_height.max(24.0);
            }
            height += config.section_gap;
        }
        height.max(1.0)
    }

    pub(super) fn section_matches_query(&self, section: &PropertyGridSection) -> bool {
        if self.settings.is_some() {
            return section
                .items
                .iter()
                .any(|item| self.settings_matches(section, item));
        }
        let query = self.query.trim().to_lowercase();
        query.is_empty()
            || section.key.to_lowercase().contains(&query)
            || section.title.to_lowercase().contains(&query)
            || section.items.iter().any(|item| {
                item.key.to_lowercase().contains(&query)
                    || item.label.to_lowercase().contains(&query)
                    || item
                        .group
                        .as_ref()
                        .is_some_and(|g| g.title.to_lowercase().contains(&query))
            })
    }

    pub(super) fn item_matches_query(
        &self,
        section: &PropertyGridSection,
        item: &PropertyGridItem,
    ) -> bool {
        if self.settings.is_some() {
            return self.settings_matches(section, item);
        }
        let query = self.query.trim().to_lowercase();
        query.is_empty()
            || section.key.to_lowercase().contains(&query)
            || section.title.to_lowercase().contains(&query)
            || item.key.to_lowercase().contains(&query)
            || item.label.to_lowercase().contains(&query)
            || item
                .group
                .as_ref()
                .is_some_and(|g| g.title.to_lowercase().contains(&query))
    }

    pub(super) fn rows(&self) -> Vec<PropertyGridRow> {
        // 固定保留滚动条槽；展开/筛选不让字段宽度反复跳动，也不遮挡重置按钮。
        let width = (self.size.0 - self.config.padding_x * 2.0 - scrollbar::GUTTER).max(1.0);
        let mut y = self.config.padding_y - self.scroll_offset;
        let mut rows = Vec::new();

        for (section_index, section) in self.sections.iter().enumerate() {
            if !self.section_matches_query(section) {
                continue;
            }
            let header_rect = Rect::new(
                self.config.padding_x,
                y,
                width,
                self.config.section_header_height,
            );
            rows.push(PropertyGridRow {
                target: PropertyGridTarget::Section(section_index),
                rect: header_rect,
                label_rect: None,
                field_rect: None,
            });
            y += self.config.section_header_height;

            if section.expanded || !self.query.trim().is_empty() {
                self.append_component_rows(section_index, &mut y, width, &mut rows);
            }

            y += self.config.section_gap;
        }

        rows
    }

    pub(super) fn content_height(&self) -> f32 {
        self.rows()
            .last()
            .map(|row| row.rect.bottom() + self.scroll_offset + self.config.padding_y)
            .unwrap_or(self.config.padding_y * 2.0)
    }

    pub(super) fn clamp_scroll(&mut self) {
        let max_scroll = (self.content_height() - self.size.1).max(0.0);
        self.scroll_offset = self.scroll_offset.clamp(0.0, max_scroll);
    }

    pub(super) fn row_at_local_point(&self, point: Point) -> Option<PropertyGridRow> {
        // 被滚动视口裁掉的行不能截取宿主页脚等外部控件的指针事件。
        if !self.local_bounds().contains(point) {
            return None;
        }
        self.rows().into_iter().find(|row| row.rect.contains(point))
    }

    pub(super) fn item_key_for_target(&self, target: PropertyGridTarget) -> Option<&str> {
        match target {
            PropertyGridTarget::Item(section, item) => self
                .sections
                .get(section)
                .and_then(|section| section.items.get(item))
                .map(|item| item.key.as_str()),
            PropertyGridTarget::Section(_) | PropertyGridTarget::Group(_, _) => None,
        }
    }

    pub(super) fn key_for_target(&self, target: PropertyGridTarget) -> Option<&str> {
        match target {
            PropertyGridTarget::Group(section, item) => self
                .sections
                .get(section)
                .and_then(|section| section.items.get(item))
                .and_then(|item| item.group.as_ref())
                .map(|group| group.id.as_str()),
            PropertyGridTarget::Section(section) => self
                .sections
                .get(section)
                .map(|section| section.key.as_str()),
            PropertyGridTarget::Item(section, item) => self
                .sections
                .get(section)
                .and_then(|section| section.items.get(item))
                .map(|item| item.key.as_str()),
        }
    }

    pub(super) fn set_hover_from_local_point(&mut self, point: Point) -> bool {
        let row = self.row_at_local_point(point);
        self.hovered_target = row.and_then(|row| match row.target {
            PropertyGridTarget::Item(_, _) => Some(row.target),
            PropertyGridTarget::Section(_) | PropertyGridTarget::Group(_, _) => None,
        });
        self.hovered_target.is_some()
    }

    pub(super) fn toggle_section(&mut self, section_index: usize) -> EventPropagation {
        let Some(section) = self.sections.get_mut(section_index) else {
            return EventPropagation::Continue;
        };
        if !section.collapsible {
            return EventPropagation::Stop;
        }
        section.expanded = !section.expanded;
        self.active_target = Some(PropertyGridTarget::Section(section_index));
        self.action = Some(PropertyGridAction::SectionToggled {
            section_key: section.key.clone(),
            expanded: section.expanded,
        });
        self.clamp_scroll();
        EventPropagation::Stop
    }

    pub(super) fn vector_axis_at(&self, row: &PropertyGridRow, point: Point) -> Option<usize> {
        let field_rect = row.field_rect?;
        let PropertyGridTarget::Item(section_index, item_index) = row.target else {
            return None;
        };
        let item = self
            .sections
            .get(section_index)
            .and_then(|section| section.items.get(item_index))?;
        let PropertyGridValue::Vector(values) = &item.value else {
            return None;
        };
        vector_axis_rects(value_rect(field_rect, item), values.len())
            .into_iter()
            .position(|rect| rect.contains(point))
    }

    pub(super) fn reset_rect(row: &PropertyGridRow) -> Option<Rect> {
        let field = row.field_rect?;
        Some(Rect::new(
            field.right() - 24.0,
            field.y + 2.0,
            22.0,
            (field.height - 4.0).max(1.0),
        ))
    }
}
