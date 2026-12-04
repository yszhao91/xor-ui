//! 原工作台下拉弹层覆盖添加组件页脚时，指针必须提交选项而不是穿透按钮。
use super::{fixture::*, *};
use crate::core::SplitDirection;
use crate::{
    InspectorComponent, InspectorDocument, InspectorEditorKind, InspectorProperty,
    InspectorSession, InspectorValue, Theme, UiRuntime,
};

fn root(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap()
}

#[test]
fn workbench_inspector_select_popup_over_add_component_commits_without_picker() {
    let mut workbench = reference_workbench(1000.0, 800.0);
    // 合法的用户Dock布局让Inspector位于窗口上半部，弹层仍有向下展开空间。
    workbench
        .restore_dock_layout_with_policy(
            DockNode::new_split(
                "root".into(),
                SplitDirection::Vertical,
                0.55,
                DockNode::new_panel("inspector".into(), PanelTab::new("inspector", "属性")),
                DockNode::new_panel("scene".into(), PanelTab::new("scene", "场景")),
            ),
            DockRestorePolicy::Legacy { revision: 2 },
        )
        .unwrap();
    let document = InspectorDocument::new(
        vec!["player".into()],
        vec![InspectorComponent::new(
            "view",
            "视图",
            vec![InspectorProperty::new(
                "mode",
                "模式",
                InspectorValue::Select {
                    selected: "模式0".into(),
                    options: (0..16).map(|index| format!("模式{index}")).collect(),
                },
                InspectorEditorKind::Select,
            )],
        )],
    );
    workbench.with_state(|state| {
        state
            .selected_inspector_mut()
            .replace_session(InspectorSession::new(document));
    });
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    let mut runtime = UiRuntime::new(workbench);
    let mut render = UIRenderContext::new_headless(1000, 800, Theme::light());
    runtime.render(&mut render);
    let field = root(&mut runtime)
        .inspector_property_field_world_rect("mode")
        .unwrap();
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        field.x + field.width / 2.0,
        field.y + field.height / 2.0,
    )));
    runtime.render(&mut render);
    let content = root(&mut runtime).inspector_content_rect().unwrap();
    let add = panels::inspector::add_component_rect(content);
    let point = Point::new(field.x + field.width / 2.0, add.y + add.height / 2.0);
    assert!(add.contains(point), "测试必须点击真实添加组件按钮范围");
    assert!(root(&mut runtime).read_state(|state| {
        state
            .selected_inspector()
            .property_popup_contains_world_point(point)
    }));

    // 对应原生鼠标按下及释放后的Click，不省略可能改变实际焦点的按下事件。
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_down(point))
            .consumed
    );
    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_click(point))
            .consumed
    );
    let workbench = root(&mut runtime);
    assert!(
        !workbench.picker.is_open(),
        "弹层点击不能打开底层组件选择器"
    );
    assert!(!workbench.read_state(|state| state.selected_inspector().property_popup_is_open()));
    assert_ne!(
        workbench.read_state(|state| state
            .selected_inspector()
            .value("mode")
            .unwrap()
            .display_text()),
        "模式0",
        "点击必须通过原属性事务提交真实选项"
    );
    assert!(workbench.take_host_commands().is_empty());
    assert!(workbench.take_inspector_update().is_some());
    assert!(
        workbench.take_inspector_update().is_none(),
        "单次点选只产生一笔作者提交"
    );
}
