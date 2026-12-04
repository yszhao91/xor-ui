use super::*;
#[test]
fn jsonc_preserves_urls_unicode_unknown_plugin_values_and_original_choices() {
    let mut model = EditorSettingsModel::new(EditorSettingKind::Editor);
    model.sections.push(EditorSettingsSection {
        key: "appearance".into(),
        label: "外观".into(),
        fields: vec![EditorSettingField {
            key: "theme".into(),
            label: "主题".into(),
            description: String::new(),
            value: EditorSettingValue::Choice {
                selected: "light".into(),
                options: vec!["light".into(), "dark".into()],
            },
            default_value: EditorSettingValue::Text("light".into()),
            read_only: false,
        }],
    });
    let json = r#"{
       // 支持注释和最后的逗号
       "appearance.theme": "dark",
       "future.plugin": {"url":"https://example.test/a/*literal*/", "中文":[1,2,],},
    }"#;
    let result = model.with_configuration_json(json).unwrap();
    assert!(
        matches!(&result.sections[0].fields[0].value,EditorSettingValue::Choice{selected,..} if selected=="dark")
    );
    assert_eq!(
        result.extra_values["future.plugin"]["url"],
        "https://example.test/a/*literal*/"
    );
    let roundtrip = result
        .with_configuration_json(&result.configuration_json())
        .unwrap();
    assert_eq!(roundtrip, result);
    assert!(
        model
            .with_configuration_json(r#"{"appearance.theme": "invalid"}"#)
            .is_err()
    );
    assert!(model.with_configuration_json("{/* missing end").is_err());
}
#[test]
fn configuration_cannot_change_scope_or_readonly_diagnostic() {
    let model = EditorSettingsModel::new(EditorSettingKind::Editor);
    let mut encoded: Value = serde_json::from_str(&model.configuration_json()).unwrap();
    encoded["$xor"]["kind"] = Value::String("project".into());
    assert!(model.with_configuration_json(&encoded.to_string()).is_err());
}

#[test]
fn deleting_an_override_resets_defaults_and_broken_legacy_shape_cannot_be_plugin_data() {
    let mut model = EditorSettingsModel::new(EditorSettingKind::Editor);
    model.sections.push(EditorSettingsSection {
        key: "files".into(),
        label: "文件".into(),
        fields: vec![
            EditorSettingField {
                key: "enabled".into(),
                label: "启用".into(),
                description: String::new(),
                value: EditorSettingValue::Bool(true),
                default_value: EditorSettingValue::Bool(false),
                read_only: false,
            },
            EditorSettingField {
                key: "diagnostic".into(),
                label: "诊断".into(),
                description: String::new(),
                value: EditorSettingValue::Text("accepted".into()),
                default_value: EditorSettingValue::Text("default".into()),
                read_only: true,
            },
        ],
    });
    let restored = model.with_configuration_json("{}").unwrap();
    assert_eq!(
        restored.sections[0].fields[0].value,
        EditorSettingValue::Bool(false)
    );
    assert_eq!(
        restored.sections[0].fields[1].value,
        model.sections[0].fields[1].value
    );
    assert!(
        model
            .with_configuration_json(r#"{"files.diagnostic":"changed"}"#)
            .is_err()
    );
    assert!(
        model
            .with_configuration_json(r#"{"kind":"project","sections":[]}"#)
            .is_err()
    );
}
