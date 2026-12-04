//! Chat标题、正文与固定底部composer共享逻辑像素几何。
use super::*;
pub(in crate::editor::workbench) fn compact(panel: Rect) -> bool {
    panel.height <= 300.0
}
pub(super) fn context_height(_panel: Rect) -> f32 {
    20.0
}
pub(super) fn header_inner(panel: Rect) -> Rect {
    inset_rect(panel, 8.0)
}
pub(super) fn session_rect(panel: Rect) -> Rect {
    let inner = header_inner(panel);
    Rect::new(inner.x, inner.y, (inner.width - 84.0).max(0.0), 24.0)
}
pub(in crate::editor::workbench) fn new_session_rect(panel: Rect) -> Rect {
    let inner = header_inner(panel);
    Rect::new(inner.right() - 80.0, inner.y, 24.0, 24.0)
}
pub(in crate::editor::workbench) fn settings_rect(panel: Rect) -> Rect {
    let inner = header_inner(panel);
    Rect::new(inner.right() - 52.0, inner.y, 24.0, 24.0)
}
pub(in crate::editor::workbench) fn more_rect(panel: Rect) -> Rect {
    let inner = header_inner(panel);
    Rect::new(inner.right() - 24.0, inner.y, 24.0, 24.0)
}
pub(super) fn header_height(_panel: Rect) -> f32 {
    36.0
}
// 矮宽Panel允许同行；窄栏改为上下两行，不能用固定148px把输入挤成1px。
fn inline_composer(panel: Rect) -> bool {
    compact(panel) && panel.width >= 320.0
}
pub(super) fn composer_rect(panel: Rect) -> Rect {
    let inner = inset_rect(panel, 10.0);
    let height = if inline_composer(panel) {
        62.0
    } else if compact(panel) {
        96.0
    } else {
        (panel.height * 0.20).clamp(114.0, 152.0)
    };
    Rect::new(inner.x, inner.bottom() - height - 22.0, inner.width, height)
}
pub(in crate::editor::workbench) fn input_rect(panel: Rect) -> Rect {
    let inner = composer_rect(panel);
    if compact(panel) {
        Rect::new(
            inner.x + 8.0,
            inner.y + 8.0,
            (inner.width - if inline_composer(panel) { 148.0 } else { 16.0 }).max(1.0),
            44.0,
        )
    } else {
        Rect::new(
            inner.x + 10.0,
            inner.y + 28.0,
            (inner.width - 20.0).max(1.0),
            (inner.height - 64.0).max(24.0),
        )
    }
}
pub(in crate::editor::workbench) fn add_context_rect(panel: Rect) -> Rect {
    let inner = composer_rect(panel);
    Rect::new(inner.x + 6., inner.bottom() - 32., 24., 24.)
}
pub(super) fn agent_rect(panel: Rect) -> Rect {
    let inner = composer_rect(panel);
    let x = if inline_composer(panel) {
        inner.right() - 132.0
    } else if compact(panel) {
        inner.x + 8.0
    } else {
        inner.x + 36.0
    };
    let desired = if compact(panel) {
        90.0
    } else {
        (inner.width * 0.29).clamp(64.0, 116.0)
    };
    // 原Send/Stop固定保留24px；只压缩picker标签，点击区不能互相覆盖。
    let available = (send_rect(panel).x - 6.0 - x).max(0.0);
    Rect::new(x, inner.bottom() - 32.0, desired.min(available), 24.0)
}
pub(in crate::editor::workbench) fn model_rect(panel: Rect) -> Rect {
    if compact(panel) {
        return Rect::default();
    }
    let inner = composer_rect(panel);
    let agent = agent_rect(panel);
    let width = (inner.right() - 44.0 - agent.right() - 6.0).max(0.0);
    Rect::new(
        agent.right() + 6.0,
        agent.y,
        if width >= 40.0 { width } else { 0.0 },
        24.0,
    )
}
pub(in crate::editor::workbench) fn send_rect(panel: Rect) -> Rect {
    let inner = composer_rect(panel);
    Rect::new(inner.right() - 34.0, inner.bottom() - 32.0, 24.0, 24.0)
}
pub(in crate::editor::workbench) fn stop_rect(panel: Rect) -> Rect {
    send_rect(panel)
}
pub(in crate::editor::workbench) fn continue_rect(panel: Rect) -> Rect {
    let inner = composer_rect(panel);
    Rect::new(inner.right() - 80.0, inner.bottom() + 2.0, 80.0, 20.0)
}
pub(super) fn hint_rect(panel: Rect, secondary: bool) -> Rect {
    let inner = composer_rect(panel);
    Rect::new(
        inner.x + 2.0,
        inner.bottom() + 4.0,
        (inner.width - if secondary { 88.0 } else { 4.0 }).max(0.0),
        18.0,
    )
}
pub(in crate::editor::workbench) fn transcript_rect(panel: Rect) -> Rect {
    let inner = inset_rect(panel, 6.0);
    let top = panel.y + header_height(panel);
    Rect::new(
        inner.x,
        top,
        inner.width,
        // 矮Panel缩小留白，35px统一标题栏下仍保留正文和完整审批按钮。
        (composer_rect(panel).y - if compact(panel) { 4.0 } else { 8.0 } - top).max(0.0),
    )
}
