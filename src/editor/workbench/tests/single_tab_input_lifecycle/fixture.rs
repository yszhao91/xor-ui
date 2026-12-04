//! 原工作台、原Inspector数据和原Runtime，不创建作者替身。
use super::*;
use crate::{Component, EditCommand, Input, UiRuntime};
pub(super) fn wb(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
pub(super) fn render(runtime: &mut UiRuntime) {
    runtime.render(&mut UIRenderContext::new_headless(
        1440,
        900,
        crate::Theme::light(),
    ));
}
pub(super) fn fixture() -> UiRuntime {
    let mut root = super::super::fixture::reference_workbench(1440., 900.);
    root.update_transform(&Transform2D::identity());
    root.layout();
    let mut runtime = UiRuntime::new(root);
    render(&mut runtime);
    runtime
}
pub(super) fn click(runtime: &mut UiRuntime, rect: Rect) {
    let point = Point::new(rect.x + rect.width / 2., rect.y + rect.height / 2.);
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        runtime.dispatch_event(&event);
    }
}
pub(super) fn inspector_draft(runtime: &mut UiRuntime) -> crate::ComponentId {
    let axis = wb(runtime).read_state(|state| {
        crate::general::property_grid::test_geometry::vector_axis_world_rect(
            state.selected_inspector().property_grid(),
            "position",
            0,
        )
    });
    click(runtime, axis);
    let original = inspector_input(runtime);
    assert_eq!(original.value, "12", "先检查原Input实际源值");
    click(runtime, original.bounds);
    assert_eq!(
        runtime.focused(),
        Some(original.id),
        "真实原Input手势完成FM交接"
    );
    runtime.dispatch_event(&UiEvent::Edit(EditCommand::SelectAll));
    let selected = inspector_input(runtime);
    assert_eq!(selected.id, original.id);
    assert_eq!(selected.selection, Some((0, 2)));
    assert_eq!(
        selected.selected.as_deref(),
        Some("12"),
        "原Edit必须真实全选，不容追加假值"
    );
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("23.5")));
    let draft = inspector_input(runtime);
    assert_eq!(draft.id, original.id);
    assert_eq!(draft.value, "23.5");
    assert_eq!(runtime.focused(), Some(original.id));
    assert_eq!(
        wb(runtime).state_snapshot().selected_property("position"),
        Some(&crate::InspectorValue::Vector(vec![12., 1.5, -4.]))
    );
    assert!(wb(runtime).read_state(|state| {
        state
            .selected_inspector()
            .property_grid()
            .is_editing_text_field()
    }));
    assert!(
        wb(runtime).take_inspector_update().is_none(),
        "未Enter前仍是原内联草稿"
    );
    runtime.focused().expect("原内联Input实际聚焦")
}
pub(super) fn prepare(runtime: &mut UiRuntime, key: &str) -> (crate::DockDetachRequest, UiRuntime) {
    assert!(
        wb(runtime)
            .dock_layout
            .detach_tab_by_key(key, Point::new(1700., 100.))
    );
    let request = wb(runtime).take_detach_requests().pop().unwrap();
    let target = wb(runtime)
        .detached_from_container(request.tab.clone(), request.container.clone(), 640., 480.)
        .unwrap();
    (request, UiRuntime::new(target))
}
pub(super) fn publish(
    source: &mut UiRuntime,
    target: &mut UiRuntime,
    request: crate::DockDetachRequest,
) {
    wb(source).commit_detach_request(request).unwrap();
    source.synchronize();
    wb(target).activate_detached_host();
    render(target);
    target.synchronize();
}
pub(super) fn input_snapshot(input: &Input) -> (crate::ComponentId, String, bool, bool, bool) {
    (
        input.id(),
        input.value().into(),
        input.focused,
        input.has_ime_preedit(),
        input.can_undo_text(),
    )
}
pub(super) fn tool(runtime: &mut UiRuntime) -> (Rect, crate::ComponentId) {
    use crate::editor::workbench::host::*;
    assert!(wb(runtime).register_tool_panel(
        EditorPanelDescriptor {
            id: "transfer.tool".into(),
            label: "原工具输入".into(),
            category: "test".into(),
            allow_close: true,
            allow_detach: true,
        },
        "scene",
        crate::DockDirection::Right
    ));
    let mut model = EditorToolPanelModel::new("transfer.tool", "原工具");
    let mut section = EditorToolSection::new("fields", "字段");
    section.items.push(EditorToolPanelItem::Field(
        EditorToolField::new(
            "value",
            "原值",
            EditorToolFieldKind::Text(EditorToolTextField::default()),
        )
        .with_value(EditorToolValue::Text("原值".into())),
    ));
    model.sections.push(section);
    assert!(wb(runtime).set_tool_panel_model(model));
    render(runtime);
    let (rect, id) = wb(runtime).read_state(|state| {
        let input = &state.tool_panel_sessions["transfer.tool"].inputs[&"value".into()];
        (
            input.transform().local_rect_to_world(input.local_bounds()),
            input.id(),
        )
    });
    assert!(
        rect.width > 20. && rect.height > 10.,
        "实际原字段应已布局：{rect:?}"
    );
    click(runtime, rect);
    assert_eq!(runtime.focused(), Some(id));
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("·原输入")));
    wb(runtime).take_tool_panel_requests();
    (rect, id)
}
pub(super) fn tool_snapshot(
    runtime: &mut UiRuntime,
) -> (crate::ComponentId, String, bool, bool, bool) {
    wb(runtime).read_state(|state| {
        input_snapshot(&state.tool_panel_sessions["transfer.tool"].inputs[&"value".into()])
    })
}
pub(super) fn tool_rect(runtime: &mut UiRuntime) -> Rect {
    wb(runtime).read_state(|state| {
        let input = &state.tool_panel_sessions["transfer.tool"].inputs[&"value".into()];
        input.transform().local_rect_to_world(input.local_bounds())
    })
}

/// 仅测试读取同一原Grid的实际内联Input，不添加产品QA Getter或写作者状态。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct InlineProbe {
    pub(super) id: crate::ComponentId,
    pub(super) bounds: Rect,
    pub(super) value: String,
    pub(super) selected: Option<String>,
    pub(super) selection: Option<(usize, usize)>,
    pub(super) focused: bool,
    pub(super) ime: bool,
    pub(super) generation: u64,
    pub(super) undo: bool,
}
pub(super) fn inspector_input(runtime: &mut UiRuntime) -> InlineProbe {
    wb(runtime).with_state(|state| {
        let mut inputs = Vec::new();
        state
            .selected_inspector_mut()
            .visit_children_mut(&mut |child| {
                if let Some(grid) = child.as_any_mut().downcast_mut::<crate::PropertyGrid>() {
                    grid.visit_children_mut(&mut |child| {
                        if let Some(input) = child.as_any_mut().downcast_mut::<Input>() {
                            inputs.push(InlineProbe {
                                id: input.id(),
                                bounds: input.transform().local_rect_to_world(input.local_bounds()),
                                value: input.value().into(),
                                selected: input.selected_text(),
                                selection: input.selection(),
                                focused: input.focused,
                                ime: input.has_ime_preedit(),
                                generation: input.content_generation(),
                                undo: input.can_undo_text(),
                            });
                        }
                    });
                }
            });
        assert_eq!(inputs.len(), 1, "真实内联Grid只有同一原Input");
        inputs.pop().unwrap()
    })
}
