//! 设置窗口只使用原Inspector选择器，真实运行时验证点选、搜索与取消。
use super::*;
use crate::{EditorSettingField, EditorSettingsSection, KeyCode, Point, Select, Theme, UiRuntime};

fn root(runtime: &mut UiRuntime) -> &mut EditorSettingsWindow {
    runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorSettingsWindow>()
        .unwrap()
}

fn runtime() -> UiRuntime {
    let mut model = EditorSettingsModel::new(EditorSettingKind::Project);
    let mut options = vec![
        "草地颜色.png".into(),
        "岩石颜色.png".into(),
        "泥土颜色.png".into(),
    ];
    options.extend((0..14).map(|index| format!("其他纹理{index}.png")));
    let value = EditorSettingValue::Choice {
        selected: "草地颜色.png".into(),
        options,
    };
    model.sections.push(EditorSettingsSection {
        key: "terrain".into(),
        label: "纹理".into(),
        fields: vec![EditorSettingField {
            key: "source".into(),
            label: "基础颜色".into(),
            description: String::new(),
            value: value.clone(),
            default_value: value,
            read_only: false,
        }],
    });
    let mut runtime = UiRuntime::new(EditorSettingsWindow::new(model, 800., 600.));
    let mut context = UIRenderContext::new_headless(800, 600, Theme::light());
    runtime.render(&mut context);
    runtime
}

fn open(runtime: &mut UiRuntime) -> Rect {
    let field = root(runtime)
        .inspector
        .property_field_world_rect("terrain/source")
        .unwrap();
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(
        field.x + 10.,
        field.y + 10.,
    )));
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        field.x + 10.,
        field.y + 10.,
    )));
    assert!(root(runtime).inspector.property_popup_is_open());
    assert_eq!(runtime.overlays().len(), 1, "只有原属性Select的一个弹层");
    field
}

fn selected(runtime: &mut UiRuntime) -> String {
    root(runtime)
        .inspector
        .value("terrain/source")
        .unwrap()
        .display_text()
}

fn select_count(component: &mut dyn Component) -> usize {
    let mut count = usize::from(component.as_any_mut().is::<Select>());
    component.visit_children_mut(&mut |child| count += select_count(child));
    count
}

#[test]
fn settings_choice_opens_searchable_popup_and_commits_specific_option() {
    let mut runtime = runtime();
    let field = open(&mut runtime);
    assert_eq!(
        select_count(runtime.root_mut()),
        1,
        "不能再叠加第二套选择控件"
    );
    assert_eq!(selected(&mut runtime), "草地颜色.png");
    // 原字段真实高度、间隙4、搜索36和两个32高选项：直接选择第三项。
    let point = Point::new(field.x + 10., field.bottom() + 4. + 36. + 64. + 12.);
    assert!(
        root(&mut runtime)
            .inspector
            .property_popup_contains_world_point(point)
    );
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert!(!root(&mut runtime).inspector.property_popup_is_open());
    assert_eq!(selected(&mut runtime), "泥土颜色.png");
    let window = root(&mut runtime);
    let submitted = model_from_inspector(&window.model, &window.inspector);
    let EditorSettingValue::Choice { selected, .. } = &submitted.sections[0].fields[0].value else {
        panic!("choice");
    };
    assert_eq!(selected, "泥土颜色.png");
}

#[test]
fn settings_choice_long_options_searches_and_saves_original_typed_model() {
    let mut runtime = runtime();
    open(&mut runtime);
    let outcome = runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("其他纹理13")));
    assert!(outcome.consumed, "搜索由获得真实焦点的原Select消费");
    assert_eq!(
        selected(&mut runtime),
        "草地颜色.png",
        "筛选不能提前提交作者值"
    );
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert_eq!(selected(&mut runtime), "其他纹理13.png");
    assert!(!root(&mut runtime).inspector.property_popup_is_open());
    let save = root(&mut runtime).action_rects().1;
    let outcome = runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        save.x + 4.,
        save.y + 4.,
    )));
    assert_eq!(outcome.application_actions.len(), 1);
    assert_eq!(
        outcome.application_actions[0].name,
        EDITOR_SETTINGS_APPLY_ACTION
    );
    let submitted: EditorSettingsModel =
        serde_json::from_str(outcome.application_actions[0].payload.as_deref().unwrap()).unwrap();
    let EditorSettingValue::Choice { selected, options } = &submitted.sections[0].fields[0].value
    else {
        panic!("choice");
    };
    assert_eq!(selected, "其他纹理13.png");
    assert_eq!(options.len(), 17, "搜索不改变持久化的完整选项列表");
}

#[test]
fn settings_choice_escape_and_window_cancel_preserve_author_value_without_apply() {
    let mut runtime = runtime();
    open(&mut runtime);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Down));
    let outcome = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    assert!(outcome.application_actions.is_empty());
    assert!(!root(&mut runtime).inspector.property_popup_is_open());
    assert_eq!(selected(&mut runtime), "草地颜色.png");
    open(&mut runtime);
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("泥土")));
    let cancel = root(&mut runtime).action_rects().0;
    let outcome = runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        cancel.x + 4.,
        cancel.y + 4.,
    )));
    assert_eq!(outcome.application_actions.len(), 1);
    assert_eq!(
        outcome.application_actions[0].name,
        EDITOR_SETTINGS_CLOSE_ACTION
    );
    assert_eq!(selected(&mut runtime), "草地颜色.png");
}
