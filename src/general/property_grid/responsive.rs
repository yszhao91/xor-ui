//! 属性行的纯响应式几何；绘制、命中、编辑和拖拽共用，不保存第二布局状态。
use super::*;

pub(super) fn value_rect(field: Rect, item: &PropertyGridItem) -> Rect {
    // 向量预留重置位置，首次拖动/修改不能导致轴换行、后续行与滚动位置跳变。
    let reset = matches!(item.value, PropertyGridValue::Vector(_))
        || (item.editor != PropertyEditorKind::Action && item.is_modified());
    Rect::new(
        field.x,
        field.y,
        (field.width - if reset { 24.0 } else { 0.0 }).max(1.0),
        field.height,
    )
}

/// 正文边界从已有单元格派生，不能跨过内边距或右侧动作区。
pub(super) fn content_rect(rect: Rect, left: f32, right: f32) -> Rect {
    Rect::new(
        rect.x + left,
        rect.y,
        (rect.width - left - right).max(0.0),
        rect.height,
    )
}

pub(super) fn axis_text_rects(axis: Rect) -> (Rect, Rect) {
    (
        Rect::new(
            axis.x + 3.0,
            axis.y,
            12.0_f32.min((axis.width - 3.0).max(0.0)),
            axis.height,
        ),
        content_rect(axis, 16.0, 3.0),
    )
}

impl PropertyGrid {
    /// 内联输入框由当前行重新定位，宽度变化和滚动沿用唯一行几何。
    pub(super) fn sync_editor_rect(&mut self) {
        let Some(rect) = self.editor_rect() else {
            return;
        };
        let edit = self.edit.as_mut().expect("编辑状态已确认");
        edit.input.transform_mut().set_position(rect.x, rect.y);
        edit.input.set_size(rect.width, rect.height);
        edit.input.update_transform(&self.transform.world_transform);
    }

    pub(super) fn editor_rect(&self) -> Option<Rect> {
        let edit = self.edit.as_ref()?;
        let target = PropertyGridTarget::Item(edit.section_index, edit.item_index);
        let row = self.rows().into_iter().find(|row| row.target == target)?;
        let item = &self.sections[edit.section_index].items[edit.item_index];
        let field = value_rect(row.field_rect.expect("属性行有字段区域"), item);
        Some(match (&item.value, edit.vector_axis) {
            (PropertyGridValue::Vector(values), Some(axis)) => {
                vector_axis_rects(field, values.len())
                    .get(axis)
                    .copied()
                    .map(|rect| axis_text_rects(rect).1)
                    .unwrap_or(field)
            }
            _ => field,
        })
    }
}

/// 标签与向量始终同行；整张属性表共享列宽，长正文在自己的单元格内显示省略。
pub(super) fn item_rects(
    config: &PropertyGridConfig,
    x: f32,
    y: f32,
    width: f32,
) -> (Rect, Rect, Rect) {
    // 标签最多占30%，保证窄栏优先保留数值区；所有类型使用同一列边界。
    let label_width = config
        .label_width
        .min(width * 0.30)
        .min((width - 96.0).max(0.0));
    let base = config.row_height.max(24.0);
    (
        Rect::new(x, y, width, base),
        Rect::new(x, y, label_width, base),
        Rect::new(x + label_width, y + 3.0, width - label_width, base - 6.0),
    )
}

pub(super) fn vector_axis_rects(field: Rect, count: usize) -> Vec<Rect> {
    if count == 0 {
        return Vec::new();
    }
    // 三轴是一个紧凑的分段字段，不按80px的硬阈值换行；宽度变化不改变行高。
    let gap = 2.0_f32.min(field.width / (count as f32 * 4.0));
    let inset = 2.0_f32.min(field.width / 4.0);
    let width = ((field.width - inset * 2.0 - gap * count.saturating_sub(1) as f32) / count as f32)
        .max(0.0);
    (0..count)
        .map(|axis| {
            Rect::new(
                field.x + inset + axis as f32 * (width + gap),
                field.y + 2.0,
                width,
                (field.height - 4.0).max(0.0),
            )
        })
        .collect()
}
