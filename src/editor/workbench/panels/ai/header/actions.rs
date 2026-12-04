//! 原模型与唯一geometry投影真实Toolbar，不保存另一份命令/焦点/命中表。
use super::*;
use crate::{Toolbar, ToolbarAppearance, ToolbarConfig, ToolbarItem};

pub(super) fn configure(state: &mut EditorWorkbenchState, panel: Rect, parent: Transform2D) {
    let model = &state.ai_model;
    let header =
        vec![
            ToolbarItem::icon_button(
                if model.history_error.is_some() {
                    "retry_history"
                } else {
                    "new"
                },
                if model.history_error.is_some() {
                    crate::SemanticIcon::Reset
                } else {
                    crate::SemanticIcon::Plus
                },
                24.0,
            )
            .tooltip(t(if model.history_error.is_some() {
                "editor.ai_retry_history"
            } else {
                "editor.ai_new_chat"
            })),
            ToolbarItem::icon_button("settings", crate::SemanticIcon::Settings, 24.0).tooltip(
                format!("{} · {}", t("editor.ai_open_settings"), model.model_label),
            ),
            ToolbarItem::icon_button("more", crate::SemanticIcon::More, 24.0).tooltip(format!(
                "Chat 操作 · {} · {} · {}",
                t("toolbar.more"),
                status::count_label(state),
                status::metadata(state)
            )),
        ];
    let context = (!geometry::compact(panel))
        .then(|| {
            ToolbarItem::icon_button("add_context", crate::SemanticIcon::Plus, 24.0)
                .tooltip(t("vscode.ai_add_context"))
                .disabled(!eligibility::can_add_context(state))
        })
        .into_iter()
        .collect();
    let submit = vec![if model.busy {
        ToolbarItem::icon_button("stop", crate::SemanticIcon::ChatCancel, 24.0)
            .tooltip(t("editor.ai_stop_generation"))
    } else {
        ToolbarItem::icon_button("send", crate::SemanticIcon::ChatSubmit, 24.0)
            .tooltip(t("editor.ai_composer_hint"))
            .disabled(!can_submit(state))
    }];
    let continuation = (model.can_continue && !model.busy)
        .then(|| {
            ToolbarItem::button("continue", t("editor.ai_continue_response"), 80.0)
                .tooltip(t("editor.ai_continue_response"))
        })
        .into_iter()
        .collect();
    let primary = !model.busy;
    let actions = &mut state.ai_transcript.workbench.actions;
    let first = geometry::new_session_rect(panel);
    let last = geometry::more_rect(panel);
    configure_toolbar(
        &mut actions.header,
        header,
        Rect::new(first.x, first.y, last.right() - first.x, first.height),
        parent,
        false,
        14.0,
    );
    configure_toolbar(
        &mut actions.context,
        context,
        geometry::add_context_rect(panel),
        parent,
        false,
        14.0,
    );
    configure_toolbar(
        &mut actions.submit,
        submit,
        geometry::send_rect(panel),
        parent,
        primary,
        if primary { 12.0 } else { 14.0 },
    );
    configure_toolbar(
        &mut actions.continuation,
        continuation,
        geometry::continue_rect(panel),
        parent,
        false,
        14.0,
    );
}

fn configure_toolbar(
    toolbar: &mut Toolbar,
    items: Vec<ToolbarItem>,
    rect: Rect,
    parent: Transform2D,
    primary: bool,
    icon_size: f32,
) {
    toolbar.config = ToolbarConfig {
        height: rect.height,
        button_height: rect.height,
        padding_x: 0.0,
        gap: 4.0,
        show_surface: false,
        appearance: if primary {
            ToolbarAppearance::Primary
        } else {
            ToolbarAppearance::Quiet
        },
        icon_size,
        keyboard_navigation: items.iter().any(|item| !item.disabled),
        // 提示仍在原Chat裁剪外绘制，内容来自这批原ToolbarItem。
        show_tooltips: false,
    };
    toolbar.set_items(items);
    toolbar.size = (rect.width, rect.height);
    toolbar.transform_mut().set_position(rect.x, rect.y);
    toolbar.update_transform(&parent);
}
