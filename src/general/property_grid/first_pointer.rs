//! 普通文本字段第一手势直接交给原Input；数值拖拽与其他控件沿用各自入口。
use super::*;
impl PropertyGrid {
    pub(super) fn begin_text_pointer_edit(
        &mut self,
        row: PropertyGridRow,
        point: Point,
        ctx: &mut crate::EventCtx,
        event: &UiEvent,
    ) -> bool {
        let PropertyGridTarget::Item(section, index) = row.target else {
            return false;
        };
        let Some(item) = self
            .sections
            .get(section)
            .and_then(|section| section.items.get(index))
        else {
            return false;
        };
        let secondary =
            event.is_pointer_button_event(PointerPhase::Down, crate::PointerButton::Right);
        if item.disabled
            || !(selectable_text(item)
                || (secondary
                    && matches!(
                        item.editor_kind(),
                        PropertyEditorKind::Number | PropertyEditorKind::Vector
                    )))
            || !row
                .field_rect
                .is_some_and(|field| value_rect(field, item).contains(point))
        {
            return false;
        }
        self.active_target = Some(row.target);
        self.pressed_target = None;
        let axis = self.vector_axis_at(&row, point);
        self.begin_edit(section, index, axis, row, ctx);
        let Some(edit) = self.edit.as_mut() else {
            return false;
        };
        if let Err(error) = edit.input.prepare_unadorned_pointer_metrics() {
            self.last_error = Some(error.to_string());
            self.edit = None;
            ctx.request_redraw();
            return true;
        }
        // 原Down只派发一次；动态Input自己声明焦点与捕获，下一事件仍访问同一edit.input。
        Component::handle_event(&mut edit.input, ctx, event) == EventPropagation::Stop
    }
}

/// 文本与只读标量共用 Input 选区；资源/颜色/向量仍保留各自的专业控件。
pub(super) fn selectable_text(item: &PropertyGridItem) -> bool {
    matches!(
        item.value,
        PropertyGridValue::Text(_) | PropertyGridValue::Number(_)
    ) && (item.editor_kind() == PropertyEditorKind::Text
        || item.editor_kind() == PropertyEditorKind::Readonly
        || item.read_only)
}
