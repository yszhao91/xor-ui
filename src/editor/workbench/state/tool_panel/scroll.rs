//! 原工具滑块的一次手势来源；不是作者代次、焦点缓存或第二位置状态。
#[derive(Debug, Clone, Copy)]
pub(in crate::editor::workbench) struct ToolPanelScrollDrag {
    pub(in crate::editor::workbench) source: super::super::view_interaction::ViewSource,
    pub(in crate::editor::workbench) start_y: f32,
    pub(in crate::editor::workbench) start_offset: f32,
}
