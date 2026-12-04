//! 使用原工作台、真实角色树和原Runtime；矮面板不能伪造整个主窗高度。
use super::*;
use crate::editor::workbench::{
    DockRestorePolicy, EditorAiConversationSummary, EditorAiModel, EditorAiSuggestion,
    EditorAiSuggestionKind, EditorWorkbench, EditorWorkbenchLayoutProfile, EditorWorkbenchProfile,
};
use crate::{DockContainerMetadata, DockEmptyBehavior, DockNode, DockPanelTab, UiEvent, UiRuntime};

pub(super) fn root(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn panel(id: &str, key: &str, role: &str) -> DockNode {
    DockNode::Panel {
        id: id.into(),
        tabs: vec![DockPanelTab::new(key, key)],
        active_tab: 0,
        container: DockContainerMetadata {
            role: Some(role.into()),
            empty: if role == "xor.workbench.editor" {
                DockEmptyBehavior::KeepVisible
            } else {
                DockEmptyBehavior::KeepHidden
            },
        },
    }
}
pub(super) fn model() -> EditorAiModel {
    EditorAiModel {
        conversation_id: "visual".into(),
        conversation_title: "真实布局会话".into(),
        draft: "原草稿".into(),
        conversations: vec![EditorAiConversationSummary {
            id: "visual".into(),
            title: "真实布局会话".into(),
            ..Default::default()
        }],
        composer_catalog: vec![EditorAiSuggestion {
            id: "general".into(),
            label: "通用助手".into(),
            kind: EditorAiSuggestionKind::Agent,
            description: "原助手目录".into(),
            insert_text: "@general".into(),
        }]
        .into(),
        ..Default::default()
    }
}
pub(super) fn fixture(width: f32, height: f32) -> (UiRuntime, UIRenderContext) {
    let mut workbench = EditorWorkbench::new_with_profile(
        1200.,
        900.,
        EditorWorkbenchProfile {
            compact_shell: true,
            layout: EditorWorkbenchLayoutProfile {
                sidebar_function_tabs: true,
                start_bottom_panel_open: false,
                ..Default::default()
            },
            ..Default::default()
        },
    );
    let bounds = workbench.dock_bounds();
    let gap = crate::core::dock::DOCK_SPLIT_GAP;
    let outer_width = width + crate::editor::workbench::DOCK_CONTENT_INSET * 2.;
    let outer_height = height
        + crate::core::dock::DOCK_TAB_BAR_HEIGHT
        + crate::editor::workbench::DOCK_CONTENT_INSET * 2.;
    let right = DockNode::new_split(
        "chat-stack".into(),
        crate::core::SplitDirection::Vertical,
        (outer_height + gap / 2.) / bounds.height,
        panel(
            "chat-region",
            "ai_assistant",
            "xor.workbench.secondary-sidebar",
        ),
        panel("reserved-region", "reserved", "xor.workbench.panel"),
    );
    let tree = DockNode::new_split(
        "root".into(),
        crate::core::SplitDirection::Horizontal,
        (bounds.width - outer_width - gap / 2.) / bounds.width,
        panel("editor-region", "scene", "xor.workbench.editor"),
        right,
    );
    workbench
        .restore_dock_layout_with_policy(tree, DockRestorePolicy::ExplicitRegions)
        .unwrap();
    workbench.set_ai_model(model());
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    let mut runtime = UiRuntime::new(workbench);
    let mut ctx = UIRenderContext::new_headless(1200, 900, crate::editor_dark_theme());
    runtime.render(&mut ctx);
    let actual = bounds_for(&mut runtime, "ai_assistant");
    assert!(
        (actual.width - width).abs() < 0.02 && (actual.height - height).abs() < 0.02,
        "必须命中真实原Panel几何：期望{width}x{height}，实际{actual:?}"
    );
    (runtime, ctx)
}
pub(super) fn bounds_for(runtime: &mut UiRuntime, key: &str) -> Rect {
    let bounds = root(runtime)
        .dock_layout
        .get_active_tab_rects()
        .into_iter()
        .find(|(id, _)| id == key)
        .expect("原AI页必须真实可见")
        .1;
    EditorWorkbench::dock_content_rect(bounds)
}
pub(super) fn click(runtime: &mut UiRuntime, rect: Rect) -> Vec<String> {
    let point = crate::Point::new(rect.x + rect.width / 2., rect.y + rect.height / 2.);
    [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ]
    .iter()
    .flat_map(|event| {
        runtime
            .dispatch_event(event)
            .application_actions
            .into_iter()
            .map(|action| action.name)
    })
    .collect()
}
pub(super) fn multiple() -> (UiRuntime, UIRenderContext) {
    let (mut runtime, mut ctx) = fixture(320., 600.);
    for key in ["chat:one", "chat:two"] {
        root(&mut runtime).open_chat_editor(key, model());
    }
    let first = root(&mut runtime)
        .dock_layout
        .take_tab_by_key("chat:one")
        .unwrap();
    assert!(root(&mut runtime).dock_layout.attach_tab_relative_to_key(
        first,
        "chat:two",
        crate::DockDirection::Left
    ));
    root(&mut runtime).layout();
    runtime.render(&mut ctx);
    for key in ["ai_assistant", "chat:one", "chat:two"] {
        assert!(bounds_for(&mut runtime, key).width > 120.);
    }
    (runtime, ctx)
}
pub(super) fn hover(runtime: &mut UiRuntime, key: &str) {
    let send = geometry::send_rect(bounds_for(runtime, key));
    runtime.dispatch_event(&UiEvent::pointer_move(crate::Point::new(
        send.x + send.width / 2.,
        send.y + send.height / 2.,
    )));
}
pub(super) fn hovered(runtime: &mut UiRuntime, key: &str) -> Option<&'static str> {
    root(runtime).read_state(|state| {
        if key == "ai_assistant" {
            state.ai_transcript.workbench.action_hover()
        } else {
            state.chat_editors[key].transcript.workbench.action_hover()
        }
    })
}
