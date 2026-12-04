//! 属性颜色仅适配共用 ColorPicker；预览、确认、取消沿用原连续作者事务。
use super::*;
use crate::{ColorPicker, ColorPickerResult};

#[derive(Debug, Clone)]
pub(super) struct PropertyGridColorEdit {
    pub(super) section: usize,
    pub(super) item: usize,
    pub(super) picker: ColorPicker,
    original: PropertyGridValue,
}

pub(super) fn value_color(value: &PropertyGridValue) -> Option<[f32; 4]> {
    match value {
        PropertyGridValue::Color(c) => Some(*c),
        PropertyGridValue::Mixed => Some([1.0; 4]),
        PropertyGridValue::Text(text) => {
            if text.trim().is_empty() {
                return Some([1.0; 4]);
            }
            crate::data_entry::color_picker::parse_hex(text)
        }
        PropertyGridValue::Vector(v) if matches!(v.len(), 3 | 4) => Some([
            v[0] as f32,
            v[1] as f32,
            v[2] as f32,
            v.get(3).copied().unwrap_or(1.0) as f32,
        ]),
        _ => None,
    }
}
fn author_value(
    original: &PropertyGridValue,
    default: Option<&PropertyGridValue>,
    c: [f32; 4],
) -> PropertyGridValue {
    let template = if matches!(original, PropertyGridValue::Mixed) {
        default.unwrap_or(original)
    } else {
        original
    };
    match template {
        PropertyGridValue::Text(_) => {
            PropertyGridValue::Text(crate::data_entry::color_picker::color_to_hex(c))
        }
        PropertyGridValue::Vector(v) => {
            PropertyGridValue::Vector(c[..v.len()].iter().map(|v| *v as f64).collect())
        }
        _ => PropertyGridValue::Color(c),
    }
}
impl PropertyGrid {
    pub(super) fn begin_color(
        &mut self,
        section: usize,
        item: usize,
        row: PropertyGridRow,
        ctx: &mut crate::EventCtx,
    ) -> EventPropagation {
        let original = self.sections[section].items[item].value.clone();
        let Some(c) = value_color(&original) else {
            return EventPropagation::Stop;
        };
        let Some(field) = row.field_rect else {
            return EventPropagation::Stop;
        };
        let field = value_rect(field, &self.sections[section].items[item]);
        let mut picker = ColorPicker::color(c)
            .position(field.x, field.y)
            .size(field.width, field.height)
            .open(true);
        if let Some((w, h)) = self.popup_viewport {
            picker.set_popup_viewport(w, h);
        }
        picker.update_transform(&self.transform.world_transform);
        self.color_edit = Some(PropertyGridColorEdit {
            section,
            item,
            picker,
            original,
        });
        self.edit = None;
        self.select_edit = None;
        ctx.request_redraw();
        EventPropagation::Stop
    }
    pub(super) fn sync_color_rect(&mut self) {
        let Some(e) = &self.color_edit else {
            return;
        };
        let target = PropertyGridTarget::Item(e.section, e.item);
        let field = self
            .rows()
            .into_iter()
            .find(|r| r.target == target)
            .and_then(|r| r.field_rect);
        let Some(e) = self.color_edit.as_mut() else {
            return;
        };
        if let Some(field) = field {
            let field = value_rect(field, &self.sections[e.section].items[e.item]);
            e.picker.transform.set_position(field.x, field.y);
            e.picker.size = (field.width, field.height);
            if let Some((w, h)) = self.popup_viewport {
                e.picker.set_popup_viewport(w, h);
            }
            e.picker.update_transform(&self.transform.world_transform);
        }
    }
    pub(super) fn consume_color_result(&mut self, ctx: &mut crate::EventCtx) {
        let Some(e) = self.color_edit.as_mut() else {
            return;
        };
        let result = e.picker.take_result();
        // 确认事件若同时带最后一次预览，优先结束事务，避免只覆盖一条动作。
        if let Some(result) = result {
            let e = self.color_edit.take().expect("checked color editor");
            let section = &mut self.sections[e.section];
            let item = &mut section.items[e.item];
            let keys = (section.key.clone(), item.key.clone());
            self.action = Some(match result {
                ColorPickerResult::Accepted(c) => {
                    let value = author_value(&e.original, item.default_value.as_ref(), c);
                    item.value = value.clone();
                    PropertyGridAction::ValueDragCommitted {
                        section_key: keys.0,
                        property_key: keys.1,
                        value,
                    }
                }
                ColorPickerResult::Cancelled => {
                    item.value = e.original;
                    PropertyGridAction::ValueDragCancelled {
                        section_key: keys.0,
                        property_key: keys.1,
                    }
                }
            });
            ctx.request_focus(self.id);
            ctx.request_redraw();
        } else if let Some(c) = e.picker.take_changed_color() {
            let section = &mut self.sections[e.section];
            let item = &mut section.items[e.item];
            let value = author_value(&e.original, item.default_value.as_ref(), c);
            if item.value != value {
                item.value = value.clone();
                self.changed_key = Some(item.key.clone());
                self.action = Some(PropertyGridAction::ValuePreviewed {
                    section_key: section.key.clone(),
                    property_key: item.key.clone(),
                    value,
                });
            }
        }
    }
    pub(super) fn handle_color_event(
        &mut self,
        ctx: &mut crate::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let Some(e) = self.color_edit.as_mut() else {
            return EventPropagation::Continue;
        };
        let result = Component::handle_event(&mut e.picker, ctx, event);
        self.consume_color_result(ctx);
        result
    }
}
