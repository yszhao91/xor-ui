//! 编辑器工作台内置面板。

use std::sync::{Arc, Mutex};

use xor_ui::core::component::Component;
use xor_ui::core::transform::Transform2D;
use xor_ui::core::{Rect, TextAlign, TextBaseline, UIRenderContext};
use xor_ui::data_display::CheckableTag;
use xor_ui::general::{StyledSurface, StyledText};
use xor_ui::{Canvas, StyleProps};

use xor_ui::Input;

use super::layout;
use super::model::EditorEntity;
use super::state::EditorWorkbenchState;
use super::theme::editor_colors;

pub(super) mod ai;
pub(super) mod console;
pub(super) mod drawing;
mod empty;
mod game;
mod hierarchy;
mod host_collection;
pub(super) mod inspector;
pub(super) mod output_log;
pub(super) mod project;
pub(super) mod row_scroll;
mod scene;
use drawing::*;
pub(super) mod tool_panel;

pub(super) use console::{console_clear_rect, console_history_rect};
pub(super) use hierarchy::configure_hierarchy_search;
#[cfg(test)]
pub(super) use hierarchy::{hierarchy_entity_rows, hierarchy_tree_nodes};
pub(super) use hierarchy::{hierarchy_tree_for_state, hierarchy_tree_rect};
pub(super) use host_collection::tree_for_state as host_panel_tree_for_state;
pub(super) use output_log::{
    clear_rect as output_log_clear_rect, configure_search as configure_output_log_search,
    filter_rects as output_log_filter_rects, follow_rect as output_log_follow_rect,
};
#[cfg(test)]
pub(super) use project::selected_asset;
pub(super) use project::{
    asset_item_view_for_tile, configure_project_directory, configure_project_search,
    project_asset_tiles, project_empty_buttons, project_filter_rects, project_filter_tag_for_chip,
};
pub(in crate::editor::workbench) use scene::{
    DOCUMENT_TOOLBAR_HEIGHT, document_toolbar_rect, document_toolbar_visible,
};
pub(super) use scene::{
    configure_scene_canvas, new_scene_canvas, scene_entity_frames, scene_view_controls,
    scene_viewport_rect, viewport_chrome_command_at,
};

pub(super) type SharedSceneCanvas = Arc<Mutex<Canvas>>;

pub(super) fn render_panel(
    panel_id: &str,
    rect: Rect,
    ctx: &mut UIRenderContext,
    state: &mut EditorWorkbenchState,
    scene_canvas: &SharedSceneCanvas,
    game_canvas: &SharedSceneCanvas,
) {
    match panel_id {
        "explorer" => super::project_browser::rendering::render(ctx, rect, state, false),
        "project" if state.project_browser.enabled && !state.project_browser.catalog => {
            super::project_browser::rendering::render(ctx, rect, state, true)
        }
        "scene" if state.project_browser.enabled && state.scene_documents.documents.is_empty() => {
            super::project_browser::rendering::overview(ctx, rect, state)
        }
        "hierarchy" => hierarchy::render(ctx, rect, state),
        "scene" if state.inline_play => game::render(ctx, rect, game_canvas),
        "scene" => scene::render(ctx, rect, state, scene_canvas),
        "inspector" if state.file_inspector.is_some() => {
            super::file_context::render(ctx, rect, state.file_inspector.as_ref().unwrap());
        }
        "inspector" => inspector::render(ctx, rect, state),
        "tools" => {
            state.command_shelf.set_bounds(rect);
            state
                .command_shelf
                .update_transform(&Transform2D::identity());
            Component::render(&mut state.command_shelf, ctx);
        }
        "project" => project::render(ctx, rect, state),
        "console" => console::render(ctx, rect, state),
        "terminal" => super::terminal::presentation::render(ctx, rect, state),
        "output_log" => output_log::render(ctx, rect, state),
        "ai_assistant" => ai::render(ctx, rect, state),
        _ if panel_id.starts_with("chat:") => {
            state.with_chat_editor(panel_id, |s| ai::render(ctx, rect, s));
        }
        _ if panel_id.starts_with("text:") => {
            if let Some(document) = state.text_documents.get_mut(&panel_id[5..]) {
                super::text_documents::render(ctx, rect, document);
            }
        }
        _ if panel_id.starts_with("resource:") => {
            super::resource_documents::render(&panel_id[9..], ctx, rect, state);
        }
        _ if state.tool_panel_sessions.contains_key(panel_id) => {
            tool_panel::render(panel_id, ctx, rect, state)
        }
        _ if state.host_panel_models.contains_key(panel_id) => {
            host_collection::render(panel_id, ctx, rect, state)
        }
        _ => draw_empty_panel(ctx, rect, panel_id),
    }
}

pub(super) fn selected_entity(state: &EditorWorkbenchState) -> EditorEntity {
    state
        .entities
        .iter()
        .find(|entity| entity.id == state.selected_entity_id)
        .cloned()
        .or_else(|| state.entities.first().cloned())
        .unwrap_or_else(|| EditorEntity::new("empty", "No Selection"))
}

pub(super) fn editor_chip(text: impl Into<String>, chip: Rect, active: bool) -> CheckableTag {
    let mut tag = CheckableTag::with_text(text)
        .checked(active)
        .size(chip.width, chip.height)
        .position(chip.x, chip.y);
    tag.update_transform(&Transform2D::identity());
    tag
}

pub(super) fn console_input_rect(rect: Rect) -> Rect {
    layout::console_input_rect(rect)
}

#[cfg(test)]
pub(super) fn console_input_for_state(rect: Rect, state: &EditorWorkbenchState) -> Input {
    console::console_input_for_state(rect, state)
}

pub(super) fn configure_console_input(input: &mut Input, rect: Rect) {
    console::configure_console_input(input, rect);
}
