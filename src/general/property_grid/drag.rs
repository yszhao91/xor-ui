//! 数值拖动的预览、单次提交和取消原事务。
use super::*;

impl PropertyGrid {
    pub(super) fn begin_numeric_drag(
        &mut self,
        row: PropertyGridRow,
        point: Point,
        ctx: &mut crate::core::EventCtx,
    ) -> bool {
        let PropertyGridTarget::Item(section_index, item_index) = row.target else {
            return false;
        };
        let Some(item) = self
            .sections
            .get(section_index)
            .and_then(|section| section.items.get(item_index))
        else {
            return false;
        };
        if item.disabled || item.read_only || !self.config.editable {
            return false;
        }
        let vector_axis = self.vector_axis_at(&row, point);
        let scrubbable = matches!(
            (&item.value, item.editor_kind(), vector_axis),
            (
                PropertyGridValue::Number(_),
                PropertyEditorKind::Number,
                None
            ) | (
                PropertyGridValue::Vector(_),
                PropertyEditorKind::Vector,
                Some(_)
            )
        );
        if !scrubbable || !row.field_rect.is_some_and(|field| field.contains(point)) {
            return false;
        }

        self.drag = Some(PropertyGridDrag {
            section_index,
            item_index,
            vector_axis,
            start_point: point,
            start_value: item.value.clone(),
            active: false,
        });
        self.active_target = Some(PropertyGridTarget::Item(section_index, item_index));
        ctx.capture_pointer(self.id);
        ctx.request_focus(self.id);
        ctx.set_cursor(CursorIcon::ResizeHorizontal);
        ctx.request_redraw();
        true
    }

    pub(super) fn update_numeric_drag(
        &mut self,
        point: Point,
        ctx: &mut crate::core::EventCtx,
    ) -> bool {
        let Some(mut drag) = self.drag.clone() else {
            return false;
        };
        let delta_x = point.x - drag.start_point.x;
        if !drag.active && delta_x.abs() < 3.0 {
            ctx.set_cursor(CursorIcon::ResizeHorizontal);
            return true;
        }
        drag.active = true;
        let step = if drag.vector_axis.is_some() {
            self.config.vector_step
        } else {
            self.config.number_step
        };
        let delta =
            f64::from(delta_x) / f64::from(self.config.drag_pixels_per_step.max(1.0)) * step;
        let value = match (&drag.start_value, drag.vector_axis) {
            (PropertyGridValue::Number(value), None) => PropertyGridValue::Number(value + delta),
            (PropertyGridValue::Vector(values), Some(axis)) => {
                let mut values = values.clone();
                let Some(value) = values.get_mut(axis) else {
                    return true;
                };
                *value += delta;
                PropertyGridValue::Vector(values)
            }
            _ => return true,
        };
        let Some(section) = self.sections.get_mut(drag.section_index) else {
            return true;
        };
        let Some(item) = section.items.get_mut(drag.item_index) else {
            return true;
        };
        if item.value != value {
            item.value = value.clone();
            self.changed_key = Some(item.key.clone());
            self.action = Some(PropertyGridAction::ValuePreviewed {
                section_key: section.key.clone(),
                property_key: item.key.clone(),
                value,
            });
        }
        self.drag = Some(drag);
        ctx.set_cursor(CursorIcon::ResizeHorizontal);
        ctx.request_redraw();
        true
    }

    pub(super) fn finish_numeric_drag(
        &mut self,
        point: Point,
        cancelled: bool,
        ctx: &mut crate::core::EventCtx,
    ) -> Option<EventPropagation> {
        let drag = self.drag.take()?;
        ctx.release_pointer(self.id);
        let section_key = self.sections.get(drag.section_index)?.key.clone();
        let property_key = self
            .sections
            .get(drag.section_index)?
            .items
            .get(drag.item_index)?
            .key
            .clone();

        if cancelled {
            if let Some(item) = self
                .sections
                .get_mut(drag.section_index)
                .and_then(|section| section.items.get_mut(drag.item_index))
            {
                item.value = drag.start_value;
            }
            self.action = Some(PropertyGridAction::ValueDragCancelled {
                section_key,
                property_key,
            });
            ctx.request_redraw();
            return Some(EventPropagation::Stop);
        }

        if drag.active {
            let value = self
                .sections
                .get(drag.section_index)?
                .items
                .get(drag.item_index)?
                .value
                .clone();
            self.action = Some(PropertyGridAction::ValueDragCommitted {
                section_key,
                property_key,
                value,
            });
            ctx.request_redraw();
            return Some(EventPropagation::Stop);
        }

        let row = self.rows().into_iter().find(|row| {
            row.target == PropertyGridTarget::Item(drag.section_index, drag.item_index)
        })?;
        let vector_axis = self.vector_axis_at(&row, point);
        Some(self.activate_item(
            drag.section_index,
            drag.item_index,
            vector_axis,
            row,
            point,
            ctx,
        ))
    }
}
