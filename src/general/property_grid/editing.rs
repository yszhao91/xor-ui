//! 原内联Input编辑、立即赋值、重置与提交规则。
use super::*;
use unicode_segmentation::UnicodeSegmentation;

impl PropertyGrid {
    pub(super) fn begin_edit(
        &mut self,
        section_index: usize,
        item_index: usize,
        vector_axis: Option<usize>,
        row: PropertyGridRow,
        ctx: &mut crate::core::EventCtx,
    ) -> EventPropagation {
        let Some(item) = self
            .sections
            .get(section_index)
            .and_then(|section| section.items.get(item_index))
            .cloned()
        else {
            return EventPropagation::Continue;
        };
        let kind = item.editor_kind();
        let read_only =
            item.read_only || !self.config.editable || kind == PropertyEditorKind::Readonly;
        if item.disabled || (read_only && !first_pointer::selectable_text(&item)) {
            return EventPropagation::Stop;
        }

        if kind == PropertyEditorKind::Color {
            return self.begin_color(section_index, item_index, row, ctx);
        }
        if kind == PropertyEditorKind::Select {
            return self.begin_select(section_index, item_index, row, ctx);
        }
        if matches!(
            kind,
            PropertyEditorKind::Checkbox | PropertyEditorKind::Action
        ) {
            return self.activate_immediate_item(section_index, item_index);
        }
        if kind == PropertyEditorKind::Readonly && !first_pointer::selectable_text(&item) {
            return EventPropagation::Stop;
        }

        let Some(field_rect) = row.field_rect else {
            return EventPropagation::Continue;
        };
        let field_rect = value_rect(field_rect, &item);
        let editor_rect = match (&item.value, vector_axis) {
            (PropertyGridValue::Vector(values), Some(axis)) if !values.is_empty() => {
                vector_axis_rects(field_rect, values.len())
                    .get(axis)
                    .copied()
                    .map(|rect| axis_text_rects(rect).1)
                    .unwrap_or(field_rect)
            }
            _ => field_rect,
        };
        let value = match (&item.value, vector_axis) {
            (PropertyGridValue::Vector(values), Some(axis)) => values
                .get(axis)
                .copied()
                .map(|value| value.to_string())
                .unwrap_or_default(),
            (PropertyGridValue::Color(color), _) => format!(
                "{:.3}, {:.3}, {:.3}, {:.3}",
                color[0], color[1], color[2], color[3]
            ),
            (PropertyGridValue::Mixed, _) => String::new(),
            // 被动摘要可缩略，编辑草稿必须采用可往返格式；未修改就提交不能损失精度。
            (PropertyGridValue::Number(value), _) => value.to_string(),
            (PropertyGridValue::Vector(values), _) => values
                .iter()
                .map(f64::to_string)
                .collect::<Vec<_>>()
                .join(", "),
            (value, _) => value.display_text(),
        };
        let config = if vector_axis.is_some() {
            // 数字编辑复用原Input，轴标记保留；避免在向量分段里再套一层输入框边框。
            InputConfig::new()
                .value(value)
                .variant(crate::InputVariant::Borderless)
                .size(crate::core::theme::Size::Small)
                .style(StyleProps::new().font_size(13.0))
        } else if first_pointer::selectable_text(&item) {
            // 与被动Text正文共用8px起点/13px实际字形，首Down切入编辑时文字不跳位。
            InputConfig::new()
                .value(value)
                .size(crate::core::theme::Size::Small)
                .style(StyleProps::new().font_size(13.0).padding_x(8.0))
        } else {
            InputConfig::new().value(value)
        };
        let mut input = Input::new(config.read_only(read_only))
            .position(editor_rect.x, editor_rect.y)
            .size(editor_rect.width, editor_rect.height);
        input.focused = true;
        input.update_transform(&self.transform.world_transform);
        self.edit = Some(PropertyGridEdit {
            section_index,
            item_index,
            vector_axis,
            input,
        });
        self.last_error = None;
        // 内联输入框是在当前指针事件中动态创建的，此时它尚未进入本帧的
        // 焦点注册树。由稳定存在的 PropertyGrid 持有焦点，再通过
        // handle_event 将键盘、文本、IME 与剪贴板事件转发给输入框，避免
        // 首次点击后焦点请求静默丢失。普通Text首Down入口随后转交同一Input的显式请求。
        ctx.request_focus(self.id);
        ctx.request_redraw();
        EventPropagation::Stop
    }

    pub(super) fn activate_immediate_item(
        &mut self,
        section_index: usize,
        item_index: usize,
    ) -> EventPropagation {
        let Some(section) = self.sections.get_mut(section_index) else {
            return EventPropagation::Continue;
        };
        let Some(item) = section.items.get_mut(item_index) else {
            return EventPropagation::Continue;
        };
        if item.disabled || item.read_only || !self.config.editable {
            return EventPropagation::Stop;
        }

        let kind = item.editor_kind();
        let value = match kind {
            PropertyEditorKind::Action => Some(action_trigger_value()),
            _ => match item.value {
                PropertyGridValue::Bool(ref mut checked) => {
                    *checked = !*checked;
                    Some(item.value.clone())
                }
                _ => None,
            },
        };
        if let Some(value) = value {
            self.changed_key = Some(item.key.clone());
            self.action = Some(PropertyGridAction::ValueChanged {
                section_key: section.key.clone(),
                property_key: item.key.clone(),
                value,
            });
        }
        EventPropagation::Stop
    }

    pub(super) fn reset_item(
        &mut self,
        section_index: usize,
        item_index: usize,
    ) -> EventPropagation {
        let Some(section) = self.sections.get_mut(section_index) else {
            return EventPropagation::Continue;
        };
        let Some(item) = section.items.get_mut(item_index) else {
            return EventPropagation::Continue;
        };
        if item.reset() {
            self.changed_key = Some(item.key.clone());
            self.action = Some(PropertyGridAction::PropertyReset {
                section_key: section.key.clone(),
                property_key: item.key.clone(),
                value: item.value.clone(),
            });
        }
        EventPropagation::Stop
    }

    pub(super) fn commit_edit(&mut self) -> bool {
        let Some(edit) = self.edit.as_ref() else {
            return false;
        };
        let Some(section) = self.sections.get(edit.section_index) else {
            self.edit = None;
            return false;
        };
        let Some(item) = section.items.get(edit.item_index) else {
            self.edit = None;
            return false;
        };
        // 只读字段的选区结束不是作者事务；绝不解析、写值或产生文档历史。
        if edit.input.config.read_only || item.read_only || !self.config.editable {
            self.edit = None;
            self.last_error = None;
            return false;
        }
        let section_key = section.key.clone();
        let property_key = item.key.clone();
        let template = if item.value.is_mixed() {
            item.default_value.as_ref().unwrap_or(&item.value)
        } else {
            &item.value
        };
        let source = edit.input.value();
        let parsed = if let Some(axis) = edit.vector_axis {
            let value = match super::parse::parse_finite_number(source) {
                Ok(value) => value,
                Err(_) => {
                    self.last_error =
                        Some(PropertyEditError::InvalidNumber(source.to_string()).to_string());
                    return false;
                }
            };
            let mut values = match template {
                PropertyGridValue::Vector(values) => values.clone(),
                _ => {
                    self.last_error = Some(PropertyEditError::IncompatibleEditor.to_string());
                    return false;
                }
            };
            let Some(axis_value) = values.get_mut(axis) else {
                self.last_error = Some(PropertyEditError::IncompatibleEditor.to_string());
                return false;
            };
            *axis_value = value;
            Ok(PropertyGridValue::Vector(values))
        } else {
            item.editor_kind().parse(source, template)
        };
        let value = match parsed {
            Ok(value) => value,
            Err(error) => {
                self.last_error = Some(error.to_string());
                return false;
            }
        };

        let changed = self
            .sections
            .get_mut(edit.section_index)
            .and_then(|section| section.items.get_mut(edit.item_index))
            .is_some_and(|item| {
                if item.value == value {
                    false
                } else {
                    item.value = value.clone();
                    true
                }
            });
        self.edit = None;
        self.last_error = None;
        if changed {
            self.changed_key = Some(property_key.clone());
            self.action = Some(PropertyGridAction::ValueChanged {
                section_key,
                property_key,
                value,
            });
        }
        changed
    }

    pub(super) fn adjust_edit_value(&mut self, direction: f64) -> bool {
        let Some(edit) = &mut self.edit else {
            return false;
        };
        if edit.input.config.read_only {
            return false;
        }
        let step = if edit.vector_axis.is_some() {
            self.config.vector_step
        } else {
            self.config.number_step
        };
        let Ok(value) = super::parse::parse_finite_number(edit.input.value()) else {
            return false;
        };
        let next = value + direction * step;
        if !next.is_finite() {
            return false;
        }
        // 步进是本地草稿编辑，复用同一替换入口以保留 Ctrl+Z，而非重绑值清空历史。
        let length = edit.input.value().graphemes(true).count();
        if edit
            .input
            .replace_grapheme_range(0, length, &next.to_string())
            .is_err()
        {
            return false;
        }
        true
    }
}
