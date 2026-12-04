//! 原行内 Input 拥有键盘时，F2 不得误开场景对象改名；复用原 fixture/作者。
use super::*;

fn inline_snapshot(runtime: &mut UiRuntime) -> (crate::ComponentId, String, bool) {
    wb(runtime).read_state(|state| {
        let edit = state.project_browser.inline.as_ref().expect("原命名输入");
        (
            edit.input.id(),
            edit.input.value().into(),
            edit.input.can_undo_text(),
        )
    })
}

fn exercise(new_file: bool) {
    let (mut runtime, mut render, _) = fixture();
    {
        let root = wb(&mut runtime);
        assert!(root.set_scene_documents(EditorSceneDocumentModel {
            revision: 1,
            active_id: "inline-scene".into(),
            documents: vec![EditorSceneDocument::new(
                "inline-scene",
                "真实场景",
                "Models/Active.xs",
                false,
            )],
            ..Default::default()
        }));
        assert!(
            root.replace_scene_model(
                EditorSceneModel::new(
                    vec![EditorEntity::new("entity:original", "原对象")],
                    Vec::new(),
                )
                .selected(["entity:original"])
            )
        );
        root.synchronize_project_document_shell(true);
    }
    runtime.render(&mut render);
    assert!(
        wb(&mut runtime)
            .visible_tab_keys()
            .contains(&"document:inline-scene".into())
    );
    assert!(
        wb(&mut runtime)
            .visible_panel_keys()
            .contains(&"scene".into())
    );
    assert_eq!(wb(&mut runtime).selected_entity_id(), "entity:original");
    assert!(wb(&mut runtime).read_state(|s| s.project_browser.scene_active));
    assert_eq!(runtime.focused(), Some(wb(&mut runtime).component_id));
    assert!(wb(&mut runtime).take_host_commands().is_empty());

    // 新建与文件改名均由真实文件树快捷键进入；不直接改 Inline/Input/焦点。
    key(
        &mut runtime,
        if new_file { KeyCode::N } else { KeyCode::F2 },
        new_file,
    );
    runtime.render(&mut render);
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("draft.custom")));
    let original = inline_snapshot(&mut runtime);
    assert_eq!(original.1, "draft.custom");
    assert!(original.2, "原 Input 已有真实 Undo 历史");
    assert_eq!(runtime.focused(), Some(original.0));
    assert!(!wb(&mut runtime).prompt_dialog.is_open());

    key(&mut runtime, KeyCode::F2, false);
    let opened = wb(&mut runtime).prompt_dialog.is_open();
    eprintln!(
        "INLINE_F2_OWNER new_file={new_file} prompt_open={opened} focus={:?}",
        runtime.focused()
    );
    assert!(!opened, "文件名 Input 的 F2 不能退化为场景对象改名");
    assert_eq!(runtime.focused(), Some(original.0));
    assert_eq!(inline_snapshot(&mut runtime), original);
    assert_eq!(wb(&mut runtime).selected_entity_id(), "entity:original");
    assert!(wb(&mut runtime).take_host_commands().is_empty());

    runtime.dispatch_event(&UiEvent::Keyboard(KeyboardEvent::new(
        KeyCode::F2,
        KeyboardEventType::Up,
    )));
    runtime.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Preedit(
        "图".into(),
        Some(3),
    )));
    assert!(wb(&mut runtime).read_state(|s| {
        s.project_browser
            .inline
            .as_ref()
            .unwrap()
            .input
            .has_ime_preedit()
    }));
    key(&mut runtime, KeyCode::F2, false);
    assert_eq!(inline_snapshot(&mut runtime), original);
    assert_eq!(runtime.focused(), Some(original.0));
    assert!(!wb(&mut runtime).prompt_dialog.is_open());
    assert!(wb(&mut runtime).read_state(|s| {
        s.project_browser
            .inline
            .as_ref()
            .unwrap()
            .input
            .has_ime_preedit()
    }));
    runtime.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Commit("图".into())));
    assert_eq!(inline_snapshot(&mut runtime).1, "draft.custom图");
    assert!(!wb(&mut runtime).read_state(|s| {
        s.project_browser
            .inline
            .as_ref()
            .unwrap()
            .input
            .has_ime_preedit()
    }));

    key(&mut runtime, KeyCode::Enter, false);
    let commands = wb(&mut runtime).take_host_commands();
    assert_eq!(commands.len(), 1, "仅一份原文件意图，不能附加对象命令");
    assert_eq!(commands[0].key, "project/inline_file");
    let request: serde_json::Value =
        serde_json::from_str(commands[0].payload.as_deref().unwrap()).unwrap();
    if new_file {
        assert_eq!(request["action"], "write_text");
        assert_eq!(request["path"], "draft.custom图");
        assert_eq!(request["create_new"], true);
    } else {
        assert_eq!(request["action"], "move");
        assert_eq!(request["path"], "file.txt");
        assert_eq!(request["destination"], "draft.custom图");
    }
    assert!(wb(&mut runtime).read_state(|s| s.project_browser.inline.as_ref().unwrap().submitted));
    assert_eq!(wb(&mut runtime).selected_entity_id(), "entity:original");
}

#[test]
fn explorer_new_name_input_f2_keeps_original_file_author_in_active_scene() {
    exercise(true);
}

#[test]
fn explorer_rename_input_f2_keeps_original_file_author_in_active_scene() {
    exercise(false);
}
