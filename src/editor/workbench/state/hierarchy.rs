//! Hierarchy 指针拖放的短生命周期状态。

use xor_ui::core::Point;

#[derive(Debug, Clone)]
pub(in crate::editor::workbench) struct HierarchyDragState {
    pub(in crate::editor::workbench) start: Point,
    pub(in crate::editor::workbench) current: Point,
    pub(in crate::editor::workbench) entity_ids: Vec<String>,
    pub(in crate::editor::workbench) target_parent_id: Option<String>,
    pub(in crate::editor::workbench) active: bool,
    pub(in crate::editor::workbench) allowed: bool,
}

impl HierarchyDragState {
    pub(in crate::editor::workbench) fn new(start: Point, entity_ids: Vec<String>) -> Self {
        Self {
            start,
            current: start,
            entity_ids,
            target_parent_id: None,
            active: false,
            allowed: false,
        }
    }

    pub(in crate::editor::workbench) fn update(
        &mut self,
        current: Point,
        target_parent_id: Option<String>,
        allowed: bool,
    ) {
        self.current = current;
        let dx = current.x - self.start.x;
        let dy = current.y - self.start.y;
        self.active |= dx * dx + dy * dy >= 25.0;
        self.target_parent_id = target_parent_id;
        self.allowed = self.active && allowed;
    }
}
