//! 属性下拉连接原 Select 控件；展开不改作者值，确认后走原属性事务。
use super::state::PropertyGridSelectEdit;
use super::*;

impl PropertyGrid {
    pub(crate) fn asset_target_at_world_point(
        &self,
        point: Point,
    ) -> Option<(String, String, AssetReference, Rect)> {
        let point = self.transform.world_point_to_local(point)?;
        let row = self.row_at_local_point(point)?;
        let PropertyGridTarget::Item(section, item) = row.target else {
            return None;
        };
        let section = &self.sections[section];
        let item = &section.items[item];
        if !self.config.editable
            || item.disabled
            || item.read_only
            || item.editor_kind() != PropertyEditorKind::Asset
        {
            return None;
        }
        let rect = value_rect(row.field_rect?, item);
        if !rect.contains(point) {
            return None;
        }
        let PropertyGridValue::Asset(reference) = &item.value else {
            return None;
        };
        Some((
            section.key.clone(),
            item.key.clone(),
            reference.clone(),
            self.transform.local_rect_to_world(rect),
        ))
    }
    pub(crate) fn property_popup_contains_world_point(&self, point: Point) -> bool {
        self.edit
            .as_ref()
            .is_some_and(|edit| edit.input.text_context_menu_contains_world_point(point))
            || self
                .color_edit
                .as_ref()
                .is_some_and(|e| e.picker.popup_contains_world_point(point))
            || self.select_edit.as_ref().is_some_and(|edit| {
                edit.select.is_open && edit.select.popup_contains_world_point(point)
            })
    }

    pub(crate) fn property_popup_is_open(&self) -> bool {
        self.edit
            .as_ref()
            .is_some_and(|edit| edit.input.text_context_menu_is_open())
            || self.color_edit.as_ref().is_some_and(|e| e.picker.is_open)
            || self
                .select_edit
                .as_ref()
                .is_some_and(|edit| edit.select.is_open)
    }
    pub(super) fn begin_select(
        &mut self,
        section_index: usize,
        item_index: usize,
        row: PropertyGridRow,
        ctx: &mut crate::core::EventCtx,
    ) -> EventPropagation {
        let item = &self.sections[section_index].items[item_index];
        let PropertyGridValue::Select { selected, options } = &item.value else {
            return EventPropagation::Stop;
        };
        let Some(field) = row.field_rect else {
            return EventPropagation::Continue;
        };
        if options.is_empty() {
            return EventPropagation::Stop;
        }
        let field = value_rect(field, item);
        let mut select = Select::new(
            SelectConfig::new()
                // 大列表统一复用Select搜索，所有Inspector宿主共享这一配置。
                .show_search(options.len() > 8)
                .size(crate::core::Size::Small)
                .options(
                    options
                        .iter()
                        .map(|value| SelectOption::new(value, value))
                        .collect(),
                ),
        )
        .position(field.x, field.y)
        .size(field.width, field.height)
        .value(selected);
        select.update_transform(&self.transform.world_transform);
        if let Some((width, height)) = self.popup_viewport {
            select.set_popup_viewport(width, height);
        }
        let center = self
            .transform
            .local_to_world(field.x + field.width / 2.0, field.y + field.height / 2.0);
        Component::handle_event(
            &mut select,
            ctx,
            &UiEvent::pointer_click(Point::new(center.0, center.1)),
        );
        self.select_edit = Some(PropertyGridSelectEdit {
            section_index,
            item_index,
            select,
        });
        self.edit = None;
        self.last_error = None;
        // 运行时会临时登记动态Select的焦点请求，下一次reconcile正式注册子控件。
        // 保留Select真实焦点ID，不能以Grid ID覆盖而让键盘事件被选择控件拒绝。
        ctx.request_redraw();
        EventPropagation::Stop
    }

    pub(super) fn sync_select_rect(&mut self) {
        let target = self
            .select_edit
            .as_ref()
            .map(|edit| PropertyGridTarget::Item(edit.section_index, edit.item_index));
        let row =
            target.and_then(|target| self.rows().into_iter().find(|row| row.target == target));
        let Some(edit) = self.select_edit.as_mut() else {
            return;
        };
        let Some(item) = self
            .sections
            .get(edit.section_index)
            .and_then(|section| section.items.get(edit.item_index))
        else {
            self.select_edit = None;
            return;
        };
        let Some(field) = row.and_then(|row| row.field_rect) else {
            self.select_edit = None;
            return;
        };
        if item.disabled || item.read_only || !self.config.editable {
            self.select_edit = None;
            return;
        }
        let field = value_rect(field, item);
        edit.select.transform.set_position(field.x, field.y);
        edit.select.size = (field.width, field.height);
        edit.select
            .update_transform(&self.transform.world_transform);
    }

    pub(super) fn handle_select_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let Some(edit) = self.select_edit.as_mut() else {
            return EventPropagation::Continue;
        };
        let before = edit.select.selected_value().map(str::to_owned);
        let propagation = Component::handle_event(&mut edit.select, ctx, event);
        let selected = edit.select.selected_value().map(str::to_owned);
        if selected != before
            && let Some(selected) = selected
        {
            let section = &mut self.sections[edit.section_index];
            let item = &mut section.items[edit.item_index];
            if let PropertyGridValue::Select { options, .. } = &item.value {
                let value = PropertyGridValue::Select {
                    selected,
                    options: options.clone(),
                };
                item.value = value.clone();
                self.changed_key = Some(item.key.clone());
                self.action = Some(PropertyGridAction::ValueChanged {
                    section_key: section.key.clone(),
                    property_key: item.key.clone(),
                    value,
                });
            }
        }
        if !edit.select.is_open {
            self.select_edit = None;
        }
        propagation
    }
}
