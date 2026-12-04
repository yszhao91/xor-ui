//! 真实视图命中、原动作资格与草稿/折叠保持；不模拟Git成功。
use super::*;
use crate::core::{DockDirection, EventCtx, Point};
use crate::{Component, EditorPanelDescriptor, EditorWorkbench, UiEvent};

fn model() -> EditorToolPanelModel {
    let mut model = EditorToolPanelModel::new("scm-fixture", "源代码管理");
    model.presentation = EditorToolPanelPresentation::SourceControl;
    model.revision = 7;
    let mut commit = EditorToolSection::new("commit", "提交");
    commit.items.push(EditorToolPanelItem::Field(
        EditorToolField::new(
            "message",
            "提交说明",
            EditorToolFieldKind::Text(EditorToolTextField {
                multiline: true,
                placeholder: "提交说明".into(),
                ..Default::default()
            }),
        )
        .with_value(EditorToolValue::Text("原草稿".into())),
    ));
    model.sections.push(commit);
    for (id, path) in [("staged", "a/shared.rs"), ("changes", "b/shared.rs")] {
        let mut section = EditorToolSection::new(id, id);
        section.collapsible = true;
        let mut table = EditorToolTable::new(id);
        table
            .columns
            .push(EditorToolTableColumn::new("path", "文件"));
        table.selection.mode = EditorToolTableSelectionMode::Single;
        let mut row = EditorToolTableRow::new(path);
        row.cells.insert("path".into(), path.into());
        table.rows.push(row);
        section.items.push(EditorToolPanelItem::Table(table));
        model.sections.push(section);
    }
    model.actions = ["commit", "stage", "unstage", "diff", "refresh"]
        .into_iter()
        .map(|id| EditorToolActionSpec::new(id, id))
        .collect();
    model
}

#[test]
fn scm_density_has_full_width_commit_and_no_table_or_footer_button_grid() {
    for width in [240., 320., 600.] {
        let m = model();
        let layout = build(Rect::new(0., 0., width, 600.), &m, 0.);
        assert!(layout.table_headers.is_empty());
        assert!(layout.items.is_empty());
        let input = layout
            .input_rects
            .iter()
            .find(|(id, _)| id.as_str() == "message")
            .unwrap()
            .1;
        let commit = layout
            .actions
            .iter()
            .find(|(id, _)| id.as_str() == "commit")
            .unwrap()
            .1;
        assert_eq!(input.width, commit.width);
        assert!(input.width > width - 30.);
        assert_eq!(commit.height, 28.);
        assert!(commit.bottom() <= layout.content_clip.y);
        assert!(
            layout
                .table_rows
                .iter()
                .all(|(_, _, bounds)| bounds.height == 24.)
        );
        assert!(
            !layout
                .actions
                .iter()
                .any(|(id, _)| matches!(id.as_str(), "stage" | "unstage" | "diff"))
        );
    }
}

#[test]
fn inline_stage_and_file_click_emit_original_single_path_qualified_requests() {
    let mut w = EditorWorkbench::new(1440., 900.);
    w.register_tool_panel(
        EditorPanelDescriptor {
            id: "scm-fixture".into(),
            label: "SCM".into(),
            category: "project".into(),
            allow_close: true,
            allow_detach: false,
        },
        "hierarchy",
        DockDirection::Center,
    );
    assert!(w.set_tool_panel_model(model()));
    w.update_transform(&crate::Transform2D::identity());
    w.layout();
    let (_, rect) = w
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(key, _)| key == "scm-fixture")
        .unwrap();
    let content = EditorWorkbench::dock_content_rect(rect);
    let layout = build(content, &model(), 0.);
    let button = layout.hits.iter().find_map(|(hit, bounds)| matches!(hit, ToolPanelHit::TableAction(table, Some(_), action) if table.as_str() == "changes" && action.as_str() == "stage").then_some(*bounds)).unwrap();
    let point = Point::new(button.x + 5., button.y + 5.);
    w.dispatch_tool_panel_event(&mut EventCtx::default(), &UiEvent::pointer_click(point));
    let events = w.take_tool_panel_requests_for(&["scm-fixture"]);
    let request = events
        .iter()
        .find_map(|event| {
            if let EditorToolPanelRequest::Action(request) = event {
                Some(request)
            } else {
                None
            }
        })
        .unwrap();
    assert_eq!(request.revision, 7);
    assert_eq!(request.action_id.as_str(), "stage");
    assert_eq!(request.table_selections.len(), 1);
    assert_eq!(
        request.table_selections[&"changes".into()],
        vec!["b/shared.rs".into()]
    );
    let row = layout
        .table_rows
        .iter()
        .find(|(id, _, _)| id.as_str() == "staged")
        .unwrap()
        .2;
    w.dispatch_tool_panel_event(
        &mut EventCtx::default(),
        &UiEvent::pointer_click(Point::new(row.x + 50., row.y + 12.)),
    );
    let events = w.take_tool_panel_requests_for(&["scm-fixture"]);
    assert!(events.iter().any(|event| matches!(event, EditorToolPanelRequest::Action(request) if request.action_id.as_str() == "diff" && request.table_selections[&"staged".into()] == vec!["a/shared.rs".into()])));
}

#[test]
fn git_fact_refresh_preserves_original_input_identity_draft_and_collapsed_group() {
    let w = EditorWorkbench::new(1440., 900.);
    // 发布入口仍沿正式工具会话，不另造SCM输入或历史。
    w.with_state(|state| {
        state.registered_tool_panels.insert("scm-fixture".into());
    });
    assert!(w.set_tool_panel_model(model()));
    let id = w.with_state(|state| {
        let session = state.tool_panel_sessions.get_mut("scm-fixture").unwrap();
        session
            .inputs
            .get_mut(&"message".into())
            .unwrap()
            .set_value("未提交中文草稿");
        session.model.sections[1].collapsed = true;
        session.inputs[&"message".into()].id()
    });
    let mut next = model();
    next.revision = 8;
    next.summary = "master · Git操作进行中".into();
    w.set_tool_panel_model_preserving_drafts(next);
    w.read_state(|state| {
        let session = &state.tool_panel_sessions["scm-fixture"];
        assert_eq!(
            session.inputs[&"message".into()].config.input_type,
            crate::InputType::Textarea
        );
        assert_eq!(
            session.inputs[&"message".into()].config.placeholder,
            "提交说明"
        );
        assert_eq!(session.inputs[&"message".into()].id(), id);
        assert_eq!(session.inputs[&"message".into()].value(), "未提交中文草稿");
        assert!(session.model.sections[1].collapsed);
    });
}

#[test]
fn collapsed_branch_input_cannot_capture_text_through_stale_focus() {
    let mut w = EditorWorkbench::new(1440., 900.);
    w.register_tool_panel(
        EditorPanelDescriptor {
            id: "scm-fixture".into(),
            label: "SCM".into(),
            category: "project".into(),
            allow_close: true,
            allow_detach: false,
        },
        "hierarchy",
        DockDirection::Center,
    );
    let mut m = model();
    let mut branch = EditorToolSection::new("branches", "分支");
    branch.collapsible = true;
    branch.collapsed = true;
    branch.items.push(EditorToolPanelItem::Field(
        EditorToolField::new(
            "branch",
            "分支",
            EditorToolFieldKind::Text(Default::default()),
        )
        .with_value(EditorToolValue::Text("feature".into())),
    ));
    m.sections.push(branch);
    assert!(w.set_tool_panel_model(m));
    w.update_transform(&crate::Transform2D::identity());
    w.layout();
    // 模拟此前展开并聚焦后收起分组，原Input仍有焦点标记。
    w.with_state(|state| {
        state
            .tool_panel_sessions
            .get_mut("scm-fixture")
            .unwrap()
            .inputs
            .get_mut(&"branch".into())
            .unwrap()
            .focused = true
    });
    w.dispatch_tool_panel_event(
        &mut EventCtx::default(),
        &UiEvent::Text(crate::core::TextEvent::new("错误输入")),
    );
    w.read_state(|state| {
        assert_eq!(
            state.tool_panel_sessions["scm-fixture"].inputs[&"branch".into()].value(),
            "feature"
        )
    });
    assert!(w.take_tool_panel_requests_for(&["scm-fixture"]).is_empty());
}

#[path = "tests/table_actions.rs"]
mod table_actions;

#[path = "tests/action_labels.rs"]
mod action_labels;
