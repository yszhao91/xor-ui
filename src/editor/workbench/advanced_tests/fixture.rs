//! 原生工作台运行时辅助；保持原数据与事件。
use super::*;

pub(super) fn workbench(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .expect("editor workbench root")
}

pub(super) fn right_down(point: Point) -> UiEvent {
    UiEvent::pointer(point, PointerButton::Right, PointerPhase::Down)
}

pub(super) fn right_click(point: Point) -> UiEvent {
    UiEvent::pointer(point, PointerButton::Right, PointerPhase::Click)
}
