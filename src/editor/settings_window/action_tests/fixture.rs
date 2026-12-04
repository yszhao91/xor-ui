//! 从实际原组件树取得Input及命中矩形，测试不合成Focus或修改预编辑字段。
use super::*;

pub(super) fn root(runtime: &mut UiRuntime) -> &mut EditorSettingsWindow {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
pub(super) fn visit(component: &mut dyn Component, run: &mut dyn FnMut(&mut dyn Component)) {
    run(component);
    component.visit_children_mut(&mut |child| visit(child, run));
}
pub(super) fn model() -> EditorSettingsModel {
    let mut model = EditorSettingsModel::new(EditorSettingKind::Editor);
    model.sections.push(EditorSettingsSection {
        key: "appearance".into(),
        label: "外观".into(),
        fields: vec![EditorSettingField {
            key: "name".into(),
            label: "名称".into(),
            description: "原文本设置".into(),
            value: EditorSettingValue::Text("原值".into()),
            default_value: EditorSettingValue::Text("原值".into()),
            read_only: false,
        }],
    });
    model
        .extra_values
        .insert("future.plugin".into(), serde_json::json!({"keep":true}));
    model
}
pub(super) fn render(runtime: &mut UiRuntime) {
    runtime.render(&mut UIRenderContext::new_headless(920, 720, Theme::light()));
}
pub(super) fn runtime() -> UiRuntime {
    let mut runtime = UiRuntime::new(EditorSettingsWindow::new(model(), 920., 720.));
    render(&mut runtime);
    runtime
}
pub(super) fn center(rect: Rect) -> Point {
    Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5)
}
pub(super) fn click(runtime: &mut UiRuntime, point: Point) -> Vec<ApplicationAction> {
    let mut actions = Vec::new();
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        actions.extend(runtime.dispatch_event(&event).application_actions);
    }
    actions
}
pub(super) fn input_state(runtime: &mut UiRuntime, id: ComponentId) -> (String, bool) {
    let mut found = None;
    visit(runtime.root_mut(), &mut |component| {
        if let Some(input) = component.as_any_mut().downcast_mut::<Input>()
            && input.id() == id
        {
            assert!(found.is_none());
            found = Some((input.value().to_owned(), input.has_ime_preedit()));
        }
    });
    found.expect("原Input实例必须保留")
}
pub(super) fn inline_input(runtime: &mut UiRuntime) -> ComponentId {
    let field = root(runtime)
        .inspector
        .property_field_world_rect("appearance/name")
        .unwrap();
    assert!(click(runtime, center(field)).is_empty());
    render(runtime);
    let mut original = None;
    visit(runtime.root_mut(), &mut |component| {
        if let Some(input) = component.as_any_mut().downcast_mut::<Input>()
            && input.value() == "原值"
        {
            assert!(original.is_none(), "仅准一个实际字段Input");
            original = Some((
                input.id(),
                input.transform.local_rect_to_world(input.local_bounds()),
            ));
        }
    });
    let (id, bounds) = original.expect("必须通过原Grid真实创建Input");
    assert!(click(runtime, center(bounds)).is_empty());
    assert_eq!(runtime.focused(), Some(id), "实际Input指针交接必须完成");
    id
}
pub(super) fn json_input(runtime: &mut UiRuntime) -> ComponentId {
    let toggle = super::super::settings_chrome::json_button(920.);
    assert!(click(runtime, center(toggle)).is_empty());
    render(runtime);
    let input = root(runtime)
        .chrome
        .json
        .as_mut()
        .expect("原JSON视图必须打开");
    let id = input.id();
    let bounds = input.transform.local_rect_to_world(input.local_bounds());
    assert!(click(runtime, center(bounds)).is_empty());
    assert_eq!(runtime.focused(), Some(id));
    id
}
