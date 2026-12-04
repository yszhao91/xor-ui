//! 设置页通过真实运行时验证过滤、JSON与原控件共用唯一作者值。
use super::*;
use crate::{EditorSettingField, EditorSettingsSection, Point, Theme, UiRuntime};
fn model() -> EditorSettingsModel {
    let mut model = EditorSettingsModel::new(EditorSettingKind::Editor);
    for (key, label, description) in [
        ("appearance", "外观", "窗口显示偏好"),
        ("files", "文件", "文件管理行为"),
    ] {
        model.sections.push(EditorSettingsSection {
            key: key.into(),
            label: label.into(),
            fields: vec![EditorSettingField {
                key: "enabled".into(),
                label: "启用".into(),
                description: description.into(),
                value: EditorSettingValue::Bool(false),
                default_value: EditorSettingValue::Bool(false),
                read_only: false,
            }],
        });
    }
    model
}
fn root(runtime: &mut UiRuntime) -> &mut EditorSettingsWindow {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn click(runtime: &mut UiRuntime, point: Point) {
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
}
#[test]
fn category_and_description_search_keep_a_checkbox_edit_in_the_original_inspector() {
    let mut runtime = UiRuntime::new(EditorSettingsWindow::new(model(), 920., 720.));
    let mut render = UIRenderContext::new_headless(920, 720, Theme::light());
    runtime.render(&mut render);
    let field = root(&mut runtime)
        .inspector
        .property_field_world_rect("appearance/enabled")
        .unwrap();
    click(&mut runtime, Point::new(field.x + 14., field.y + 14.));
    assert!(matches!(
        root(&mut runtime).inspector.value("appearance/enabled"),
        Some(InspectorValue::Bool(true))
    ));
    let category = root(&mut runtime).categories_rect();
    click(&mut runtime, Point::new(category.x + 20., category.y + 65.));
    assert!(
        root(&mut runtime)
            .inspector
            .property_field_rect("appearance/enabled")
            .is_none()
    );
    let saved = root(&mut runtime).current_model();
    assert_eq!(
        saved.sections[0].fields[0].value,
        EditorSettingValue::Bool(true)
    );
    root(&mut runtime)
        .inspector
        .filter_settings_category(None, &mut EventCtx::default())
        .unwrap();
    root(&mut runtime).inspector.set_query("窗口显示偏好");
    assert!(
        root(&mut runtime)
            .inspector
            .property_field_rect("appearance/enabled")
            .is_some()
    );
    assert!(
        root(&mut runtime)
            .inspector
            .property_field_rect("files/enabled")
            .is_none()
    );
}
#[test]
fn json_view_uses_the_same_values_preserves_unknown_plugin_data_and_blocks_invalid_save() {
    let mut runtime = UiRuntime::new(EditorSettingsWindow::new(model(), 920., 720.));
    let json = super::settings_chrome::json_button(920.);
    click(&mut runtime, Point::new(json.x + 10., json.y + 10.));
    root(&mut runtime).chrome.json.as_mut().unwrap().set_value(
        r#"{
       // 配置可手动维护
       "appearance.enabled":true,
       "future.plugin":{"option":"中文"},
    }"#,
    );
    click(&mut runtime, Point::new(json.x + 10., json.y + 10.));
    let edited = root(&mut runtime).current_model();
    assert_eq!(
        edited.sections[0].fields[0].value,
        EditorSettingValue::Bool(true)
    );
    assert_eq!(edited.extra_values["future.plugin"]["option"], "中文");
    click(&mut runtime, Point::new(json.x + 10., json.y + 10.));
    root(&mut runtime)
        .chrome
        .json
        .as_mut()
        .unwrap()
        .set_value(r#"{"appearance.enabled":"invalid"}"#);
    let save = root(&mut runtime).action_rects().1;
    let result = runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        save.x + 10.,
        save.y + 10.,
    )));
    assert!(result.application_actions.is_empty());
    assert!(root(&mut runtime).feedback.is_some());
    assert!(
        root(&mut runtime).chrome.json.is_some(),
        "错误不能丢掉用户JSON草稿"
    );
}
#[test]
fn json_switch_clears_transient_secret_without_serializing_it() {
    let mut window =
        EditorSettingsWindow::new(model(), 920., 720.).with_secret_field("凭据", "输入凭据");
    window
        .secret
        .as_mut()
        .unwrap()
        .input
        .set_value("transient-secret");
    window
        .toggle_settings_json(&mut EventCtx::default())
        .unwrap();
    assert!(
        !window
            .chrome
            .json
            .as_ref()
            .unwrap()
            .value()
            .contains("transient-secret")
    );
    assert!(matches!(window.take_secret_edit(), EditorSecretEdit::Keep));
}

#[test]
fn json_roundtrip_synchronizes_the_original_leading_choice_without_overwriting_it() {
    let mut model = model();
    model.sections[0].fields[0] = EditorSettingField {
        key: "theme".into(),
        label: "主题".into(),
        description: String::new(),
        value: EditorSettingValue::Choice {
            selected: "Light".into(),
            options: vec!["Light".into(), "Dark".into()],
        },
        default_value: EditorSettingValue::Choice {
            selected: "Light".into(),
            options: vec!["Light".into(), "Dark".into()],
        },
        read_only: false,
    };
    let mut window =
        EditorSettingsWindow::new(model, 920., 720.).with_leading_choice("appearance", "theme");
    window
        .toggle_settings_json(&mut EventCtx::default())
        .unwrap();
    window
        .chrome
        .json
        .as_mut()
        .unwrap()
        .set_value(r#"{"appearance.theme":"Dark"}"#);
    window
        .toggle_settings_json(&mut EventCtx::default())
        .unwrap();
    assert_eq!(
        window
            .leading_choice
            .as_ref()
            .unwrap()
            .select
            .selected_value(),
        Some("Dark")
    );
    assert!(
        matches!(&window.current_model().sections[0].fields[0].value,EditorSettingValue::Choice{selected,..} if selected=="Dark")
    );
}

#[path = "settings_tests/responsive_category.rs"]
mod responsive_category;
