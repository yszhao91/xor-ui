//! 跨模块UI合同通过原行几何定位实际指针目标，不复制固定坐标或布局公式。
use super::*;

pub(crate) fn vector_axis_world_rect(grid: &PropertyGrid, key: &str, axis: usize) -> Rect {
    let row = grid
        .rows()
        .into_iter()
        .find(|row| grid.item_key_for_target(row.target) == Some(key))
        .expect("实际属性行");
    let PropertyGridTarget::Item(section, index) = row.target else {
        unreachable!()
    };
    let item = &grid.sections[section].items[index];
    let PropertyGridValue::Vector(values) = &item.value else {
        panic!("目标必须为向量")
    };
    let field = value_rect(row.field_rect.expect("向量字段"), item);
    let rect = vector_axis_rects(field, values.len())[axis];
    grid.transform.local_rect_to_world(rect)
}

pub(crate) fn section_action_world_rects(grid: &PropertyGrid, key: &str) -> (Rect, Rect, Rect) {
    let row = grid
        .rows()
        .into_iter()
        .find(|row| match row.target {
            PropertyGridTarget::Section(index) => grid.sections[index].key == key,
            _ => false,
        })
        .expect("实际分节标题");
    let (up, down, remove) = section_action_rects(row.rect);
    (
        grid.transform.local_rect_to_world(up),
        grid.transform.local_rect_to_world(down),
        grid.transform.local_rect_to_world(remove),
    )
}
