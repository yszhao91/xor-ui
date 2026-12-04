//! 属性与分节动作的原激活协调；动作仍由唯一Grid产生。
use super::*;

impl PropertyGrid {
    pub(super) fn clear_asset_item(&mut self, section: usize, index: usize) -> EventPropagation {
        let item = &self.sections[section].items[index];
        if item.disabled || item.read_only || !self.config.editable {
            return EventPropagation::Stop;
        }
        let PropertyGridValue::Asset(reference) = &item.value else {
            return EventPropagation::Continue;
        };
        let value = PropertyGridValue::Asset(AssetReference::empty(&reference.asset_type));
        self.sections[section].items[index].value = value.clone();
        self.action = Some(PropertyGridAction::ValueChanged {
            section_key: self.sections[section].key.clone(),
            property_key: self.sections[section].items[index].key.clone(),
            value,
        });
        EventPropagation::Stop
    }
    pub(super) fn section_action(
        &mut self,
        section_index: usize,
        row: &PropertyGridRow,
        point: Point,
    ) -> Option<EventPropagation> {
        let section = self.sections.get(section_index)?;
        let (up, down, remove) = section_action_rects(row.rect);
        let action = if section.reorderable && up.contains(point) {
            Some(PropertyGridAction::SectionMoveRequested {
                section_key: section.key.clone(),
                offset: -1,
            })
        } else if section.reorderable && down.contains(point) {
            Some(PropertyGridAction::SectionMoveRequested {
                section_key: section.key.clone(),
                offset: 1,
            })
        } else if section.removable && remove.contains(point) {
            Some(PropertyGridAction::SectionRemoveRequested {
                section_key: section.key.clone(),
            })
        } else {
            None
        };
        action.map(|action| {
            self.action = Some(action);
            EventPropagation::Stop
        })
    }

    pub(super) fn activate_item(
        &mut self,
        section_index: usize,
        item_index: usize,
        vector_axis: Option<usize>,
        row: PropertyGridRow,
        point: Point,
        ctx: &mut crate::core::EventCtx,
    ) -> EventPropagation {
        let Some(item) = self
            .sections
            .get(section_index)
            .and_then(|section| section.items.get(item_index))
        else {
            return EventPropagation::Continue;
        };

        self.active_target = Some(PropertyGridTarget::Item(section_index, item_index));
        if item.is_modified() && Self::reset_rect(&row).is_some_and(|reset| reset.contains(point)) {
            return self.reset_item(section_index, item_index);
        }
        if item.editor_kind() == PropertyEditorKind::Asset {
            if item.disabled || item.read_only || !self.config.editable {
                return EventPropagation::Stop;
            }
            let PropertyGridValue::Asset(current) = &item.value else {
                return EventPropagation::Stop;
            };
            if let Some(field) = row.field_rect {
                let rect = value_rect(field, item);
                let field = crate::AssetField::new(current.clone()).size(rect.width, rect.height);
                match field.action_at(Point::new(point.x - rect.x, point.y - rect.y)) {
                    Some(crate::AssetFieldAction::Clear) => {
                        return self.clear_asset_item(section_index, item_index);
                    }
                    Some(crate::AssetFieldAction::Locate) => {
                        self.action = Some(PropertyGridAction::AssetLocateRequested {
                            reference: current.clone(),
                        });
                        return EventPropagation::Stop;
                    }
                    _ => {}
                }
            }
            let anchor = row
                .field_rect
                .map(|rect| self.transform.local_rect_to_world(rect))
                .unwrap_or_else(|| self.transform.local_rect_to_world(row.rect));
            self.action = Some(PropertyGridAction::AssetPickerRequested {
                section_key: self.sections[section_index].key.clone(),
                property_key: item.key.clone(),
                current: current.clone(),
                anchor,
            });
            return EventPropagation::Stop;
        }
        self.begin_edit(section_index, item_index, vector_axis, row, ctx)
    }

    pub(super) fn activate_row(
        &mut self,
        row: PropertyGridRow,
        point: Point,
        ctx: &mut crate::core::EventCtx,
    ) -> EventPropagation {
        match row.target {
            PropertyGridTarget::Group(section, item) => {
                let result = self.toggle_group(section, item);
                ctx.request_redraw();
                result
            }
            PropertyGridTarget::Section(index) => self
                .section_action(index, &row, point)
                .unwrap_or_else(|| self.toggle_section(index)),
            PropertyGridTarget::Item(section, item) => {
                let vector_axis = self.vector_axis_at(&row, point);
                self.activate_item(section, item, vector_axis, row, point, ctx)
            }
        }
    }
}
