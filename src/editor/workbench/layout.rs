//! 编辑器工作台布局计算。

#[cfg(test)]
#[path = "layout/tests.rs"]
mod tests;

use xor_ui::core::Rect;

mod project;
pub(super) use project::{
    PROJECT_PREVIEW_HEIGHT, project_asset_tile_rects, project_assets_rect, project_directory_rect,
    project_filter_rects, project_footer_rect, project_search_rect, project_tile_columns,
};

use super::EditorWorkbenchProfile;
use super::model::{AssetFilter, EditorEntity, ToolbarButtonSpec};
use super::{
    DOCK_CONTENT_INSET, DOCK_TAB_BAR_HEIGHT, MENU_BAR_HEIGHT, MIN_WORKBENCH_HEIGHT,
    STATUS_BAR_HEIGHT, TOOLBAR_HEIGHT,
};

pub(super) fn dock_bounds_for_size(width: f32, height: f32) -> Rect {
    dock_bounds_for_profile(width, height, &EditorWorkbenchProfile::default())
}

pub(super) fn toolbar_height(profile: &EditorWorkbenchProfile) -> f32 {
    if profile.compact_shell {
        return if profile.persistent_toolbar() {
            34.0
        } else {
            0.0
        };
    }
    if profile.grouped_toolbar && profile.show_edit_mode_stack {
        96.0
    } else {
        TOOLBAR_HEIGHT
    }
}

pub(super) fn dock_bounds_for_profile(
    width: f32,
    height: f32,
    profile: &EditorWorkbenchProfile,
) -> Rect {
    let toolbar_height = toolbar_height(profile);
    let sidebar = sidebar_width(width, profile);
    Rect::new(
        sidebar,
        menu_height(profile) + toolbar_height,
        width.max(320.0) - sidebar,
        (height.max(MIN_WORKBENCH_HEIGHT)
            - menu_height(profile)
            - toolbar_height
            - status_height(profile))
        .max(240.0),
    )
}

pub(super) fn sidebar_width(width: f32, profile: &EditorWorkbenchProfile) -> f32 {
    if width >= 480.0 && !profile.sidebar_panel_keys.is_empty() {
        if profile.compact_shell { 48.0 } else { 60.0 }
    } else if width >= 760.0 && !profile.sidebar_toolbar_keys.is_empty() {
        44.0
    } else {
        0.0
    }
}

pub(super) fn menu_bar_rect(size: (f32, f32)) -> Rect {
    Rect::new(0.0, 0.0, size.0, MENU_BAR_HEIGHT)
}

pub(super) fn toolbar_rect(size: (f32, f32), profile: &EditorWorkbenchProfile) -> Rect {
    Rect::new(0.0, menu_height(profile), size.0, toolbar_height(profile))
}
pub(super) fn menu_height(profile: &EditorWorkbenchProfile) -> f32 {
    if profile.compact_shell {
        35.0
    } else {
        MENU_BAR_HEIGHT
    }
}
pub(super) fn status_height(profile: &EditorWorkbenchProfile) -> f32 {
    if profile.compact_shell {
        22.0
    } else {
        STATUS_BAR_HEIGHT
    }
}

pub(super) fn status_bar_rect(size: (f32, f32)) -> Rect {
    Rect::new(0.0, size.1 - STATUS_BAR_HEIGHT, size.0, STATUS_BAR_HEIGHT)
}

pub(super) fn dock_content_rect(panel_rect: Rect) -> Rect {
    Rect::new(
        panel_rect.x + DOCK_CONTENT_INSET,
        panel_rect.y + DOCK_TAB_BAR_HEIGHT + DOCK_CONTENT_INSET,
        (panel_rect.width - DOCK_CONTENT_INSET * 2.0).max(0.0),
        (panel_rect.height - DOCK_TAB_BAR_HEIGHT - DOCK_CONTENT_INSET * 2.0).max(0.0),
    )
}

pub(super) fn toolbar_buttons_for_width(
    width: f32,
    profile: &EditorWorkbenchProfile,
) -> &'static [ToolbarButtonSpec] {
    if profile.toolbar_compact.is_empty() && profile.toolbar_wide.is_empty() {
        &[]
    } else if width < profile.toolbar_compact_breakpoint {
        profile.toolbar_compact
    } else {
        profile.toolbar_wide
    }
}

pub(super) fn hierarchy_tree_rect(rect: Rect) -> Rect {
    let inner = inset_rect(rect, 4.0);
    Rect::new(
        inner.x,
        inner.y + 40.0,
        inner.width,
        (inner.height - 40.0).max(0.0),
    )
}

#[cfg(test)]
pub(super) fn hierarchy_entity_rows(
    rect: Rect,
    entities: &[EditorEntity],
) -> Vec<(EditorEntity, Rect)> {
    let tree_rect = hierarchy_tree_rect(rect);
    let mut y = tree_rect.y;
    entities
        .iter()
        .cloned()
        .map(|entity| {
            let row = Rect::new(tree_rect.x, y, tree_rect.width, 26.0);
            y += 26.0;
            (entity, row)
        })
        .collect()
}

pub(super) fn scene_viewport_rect(rect: Rect, show_view_controls: bool) -> Rect {
    if !show_view_controls {
        return rect;
    }
    Rect::new(
        rect.x,
        rect.y + 32.0,
        rect.width,
        (rect.height - 32.0).max(0.0),
    )
}

/// 作者参考框直接消费本次视口，不能独自再扣除控件条高度。
pub(super) fn scene_entity_frames(
    viewport: Rect,
    entities: &[EditorEntity],
) -> Vec<(EditorEntity, Rect)> {
    entities
        .iter()
        .filter_map(|entity| {
            let (fx, fy, fw, fh) = entity.preview_frame?;
            let frame = Rect::new(
                viewport.x + viewport.width * fx,
                viewport.y + viewport.height * fy,
                (viewport.width * fw).max(42.0),
                (viewport.height * fh).max(32.0),
            );
            Some((entity.clone(), frame))
        })
        .collect()
}

pub(super) fn console_input_rect(rect: Rect) -> Rect {
    let inner = inset_rect(rect, 4.0);
    Rect::new(
        inner.x,
        inner.bottom() - 34.0,
        inner.width,
        30.0_f32.min(inner.height.max(0.0)),
    )
}

pub(super) fn inset_rect(rect: Rect, inset: f32) -> Rect {
    Rect::new(
        rect.x + inset,
        rect.y + inset,
        (rect.width - inset * 2.0).max(0.0),
        (rect.height - inset * 2.0).max(0.0),
    )
}
