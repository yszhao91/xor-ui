//! 完整Down→Up→Click不得先Blur原Input清预编辑，再将旧值误认作已完成输入。
use super::*;

fn assert_original_ime_is_preserved(json: bool) {
    let mut runtime = runtime();
    let id = if json {
        json_input(&mut runtime)
    } else {
        inline_input(&mut runtime)
    };
    let draft = if json {
        r#"{"appearance.name":"JSON草稿","future.plugin":{"keep":true}}"#
    } else {
        "普通草稿"
    };
    runtime.dispatch_event(&UiEvent::Edit(EditCommand::SelectAll));
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new(draft)));
    assert_eq!(input_state(&mut runtime, id), (draft.to_owned(), false));
    for ime in [
        ImeEvent::Enabled,
        ImeEvent::Preedit("pin'yin".into(), Some(7)),
    ] {
        assert!(
            runtime
                .dispatch_event(&UiEvent::Ime(ime))
                .application_actions
                .is_empty()
        );
    }
    assert_eq!(input_state(&mut runtime, id), (draft.to_owned(), true));
    let before = root(&mut runtime).current_model();
    let save = center(root(&mut runtime).action_rects().1);
    for event in [
        UiEvent::pointer_down(save),
        UiEvent::pointer_up(save),
        UiEvent::pointer_click(save),
    ] {
        assert!(
            runtime
                .dispatch_event(&event)
                .application_actions
                .is_empty(),
            "IME尚未结束，原Apply不能发出"
        );
        assert_eq!(runtime.focused(), Some(id), "每个真实指针阶段仍归原Input");
        assert_eq!(input_state(&mut runtime, id), (draft.to_owned(), true));
        assert_eq!(root(&mut runtime).current_model(), before);
    }
    assert!(
        root(&mut runtime).feedback.is_some(),
        "沿原提交校验反馈组合输入尚未结束"
    );
    // 原IME正常结束后同一Input仍可继续；下一轮真实按压仅提交一次原模型。
    runtime.dispatch_event(&UiEvent::Ime(ImeEvent::Preedit(String::new(), None)));
    runtime.dispatch_event(&UiEvent::Ime(ImeEvent::Disabled));
    assert_eq!(input_state(&mut runtime, id), (draft.to_owned(), false));
    let applied = click(&mut runtime, save);
    assert_eq!(applied.len(), 1);
    assert_eq!(applied[0].name, EDITOR_SETTINGS_APPLY_ACTION);
    let model: EditorSettingsModel =
        serde_json::from_str(applied[0].payload.as_deref().unwrap()).unwrap();
    assert_eq!(
        model.sections[0].fields[0].value,
        EditorSettingValue::Text(if json { "JSON草稿" } else { "普通草稿" }.into())
    );
    assert_eq!(model.extra_values["future.plugin"]["keep"], true);
}

#[test]
fn settings_footer_json_pointer_save_keeps_actual_ime_input_and_draft() {
    assert_original_ime_is_preserved(true);
}
#[test]
fn settings_footer_plain_pointer_save_keeps_actual_ime_input_and_draft() {
    assert_original_ime_is_preserved(false);
}
