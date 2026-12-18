//! 文档工具带与Canvas共用唯一保留区；不在可拾取画面上叠透明热区。
use super::*;
use crate::SceneEditCapability;

/// 原Grouped布局的28px按钮与12px组标题所需总高，不缩字或按钮。
pub(in crate::editor::workbench) const HEIGHT: f32 = 46.0;

pub(in crate::editor::workbench) fn document_toolbar_visible(state: &EditorWorkbenchState) -> bool {
    state.profile.compact_shell
        && !state.profile.persistent_toolbar()
        && state.document_tools.is_none()
        && state
            .scene_edit_mode_registry
            .get(state.scene_edit_modes.active())
            .is_some_and(|mode| mode.has_capability(SceneEditCapability::VIEWPORT_TOOLBAR))
}

pub(in crate::editor::workbench) fn document_toolbar_rect(
    rect: Rect,
    state: &EditorWorkbenchState,
) -> Option<Rect> {
    if !document_toolbar_visible(state) || rect.width < 44.0 || rect.height < HEIGHT {
        return None;
    }
    let viewport = layout::scene_viewport_rect(rect, scene_view_controls_visible(state));
    if viewport.height < HEIGHT {
        return None;
    }
    Some(Rect::new(
        viewport.x,
        viewport.y,
        viewport.width,
        HEIGHT.min(viewport.height),
    ))
}
