//! 瞬态密钥不进入普通提交，保留/替换/明确删除与失败恢复合同。
use super::*;
use crate::{Point, UiRuntime};

#[test]
fn secret_settings_save_payload_has_no_key_and_host_consumes_draft_once() {
    let mut window = EditorSettingsWindow::new(
        EditorSettingsModel::new(EditorSettingKind::Editor),
        800.,
        600.,
    )
    .with_secret_field("API key", "blank keeps saved key");
    window
        .secret
        .as_mut()
        .unwrap()
        .input
        .set_value("fake-secret-never-serialize");
    let save = window.action_rects().1;
    let mut runtime = UiRuntime::new(window);
    let outcome = runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        save.x + 4.,
        save.y + 4.,
    )));
    let payload = outcome.application_actions[0].payload.as_deref().unwrap();
    assert!(!payload.contains("fake-secret"));
    let window = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorSettingsWindow>()
        .unwrap();
    assert!(
        matches!(window.take_secret_edit(), EditorSecretEdit::Replace(key) if key == "fake-secret-never-serialize")
    );
    assert!(matches!(window.take_secret_edit(), EditorSecretEdit::Keep));
}

#[test]
fn secret_settings_primary_choice_and_advanced_group_preserve_author_fields() {
    use crate::{EditorSettingField, EditorSettingsSection};
    let mut model = EditorSettingsModel::new(EditorSettingKind::Editor);
    let field = |key: &str, value: EditorSettingValue| EditorSettingField {
        key: key.into(),
        label: key.into(),
        description: String::new(),
        value: value.clone(),
        default_value: value,
        read_only: false,
    };
    model.sections.push(EditorSettingsSection {
        key: "connection".into(),
        label: "Connection".into(),
        fields: vec![
            field(
                "provider",
                EditorSettingValue::Choice {
                    selected: "First".into(),
                    options: vec!["First".into(), "Second".into()],
                },
            ),
            field("model", EditorSettingValue::Text("original-model".into())),
            field(
                "endpoint",
                EditorSettingValue::Text("original-endpoint".into()),
            ),
        ],
    });
    fn callback(new: &mut EditorSettingsModel, old: &EditorSettingsModel) -> Result<(), String> {
        if new.sections[0].fields[0].value != old.sections[0].fields[0].value {
            new.sections[0].fields[2].value = EditorSettingValue::Text("second-endpoint".into());
        }
        Ok(())
    }
    let mut window = EditorSettingsWindow::new(model, 800., 600.)
        .with_secret_field("Key", "")
        .with_model_change(callback)
        .with_leading_choice("connection", "provider")
        .with_advanced_fields("Advanced", &["connection/endpoint"]);
    let document = window.inspector.session().document();
    assert!(
        document.components[0]
            .properties
            .iter()
            .all(|property| property.id != "connection/provider")
    );
    let advanced = document.components[0]
        .properties
        .iter()
        .find(|property| property.id == "connection/endpoint")
        .unwrap();
    assert!(!advanced.group.as_ref().unwrap().initially_expanded);
    window
        .secret
        .as_mut()
        .unwrap()
        .input
        .set_value("old-provider-draft");
    window
        .leading_choice
        .as_mut()
        .unwrap()
        .select
        .set_value("Second");
    window.reconcile_model();
    assert!(matches!(window.take_secret_edit(), EditorSecretEdit::Keep));
    let actual = window.current_model();
    assert_eq!(
        actual.sections[0].fields[2].value,
        EditorSettingValue::Text("second-endpoint".into())
    );
    assert_eq!(
        actual.sections[0].fields[1].value,
        EditorSettingValue::Text("original-model".into())
    );
    assert_eq!(actual.sections[0].fields.len(), 3);

    // 同一选择控件实际展开/点击，确认根窗口收到联动，而非只验证直接 setter。
    let mut runtime = UiRuntime::new(window);
    let mut ctx = UIRenderContext::new_headless(800, 600, crate::Theme::light());
    runtime.render(&mut ctx);
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(192., 78.)));
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(192., 78.)));
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(192., 114.)));
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(192., 114.)));
    let window = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorSettingsWindow>()
        .unwrap();
    assert!(
        matches!(&window.current_model().sections[0].fields[0].value, EditorSettingValue::Choice { selected, .. } if selected == "First")
    );
}

#[test]
fn secret_settings_blank_keeps_key_clear_is_explicit_and_failure_restores() {
    let mut window = EditorSettingsWindow::new(
        EditorSettingsModel::new(EditorSettingKind::Editor),
        800.,
        600.,
    )
    .with_secret_field("API key", "");
    assert!(matches!(window.take_secret_edit(), EditorSecretEdit::Keep));
    window.restore_secret_edit(EditorSecretEdit::Replace("fake-restore".into()));
    let edit = window.take_secret_edit();
    assert!(!format!("{edit:?}").contains("fake-restore"));
    window.restore_secret_edit(edit);
    assert_eq!(
        window.secret.as_ref().unwrap().input.value(),
        "fake-restore"
    );
    let delete = window.secret_delete_rect();
    let mut runtime = UiRuntime::new(window);
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        delete.x + 4.,
        delete.y + 4.,
    )));
    let window = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorSettingsWindow>()
        .unwrap();
    assert!(matches!(
        window.take_secret_edit(),
        EditorSecretEdit::Delete
    ));
    assert!(matches!(window.take_secret_edit(), EditorSecretEdit::Keep));
}
