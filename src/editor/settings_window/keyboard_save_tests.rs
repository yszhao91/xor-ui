//! 原设置页修改后经真实Tab寻找保存；不合成Focus、不调用submit_model或新Writer。
use super::*;
use crate::{Button, ComponentId, EditorSettingField, EditorSettingsSection, Input, KeyCode};
use crate::{KeyboardEvent, KeyboardEventType, Point, Theme, Toolbar, UiRuntime};

fn window(runtime: &mut UiRuntime) -> &mut EditorSettingsWindow {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn click(runtime: &mut UiRuntime, point: Point) {
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
}
fn visit(component: &mut dyn Component, run: &mut dyn FnMut(&mut dyn Component)) {
    run(component);
    component.visit_children_mut(&mut |child| visit(child, run));
}
fn fixture() -> UiRuntime {
    let mut model = EditorSettingsModel::new(EditorSettingKind::Editor);
    model.sections.push(EditorSettingsSection {
        key: "appearance".into(),
        label: "外观".into(),
        fields: vec![EditorSettingField {
            key: "enabled".into(),
            label: "启用".into(),
            description: "原设置值".into(),
            value: EditorSettingValue::Bool(false),
            default_value: EditorSettingValue::Bool(false),
            read_only: false,
        }],
    });
    model
        .extra_values
        .insert("future.plugin".into(), serde_json::json!({"keep":"原数据"}));
    let mut runtime = UiRuntime::new(EditorSettingsWindow::new(model, 920., 720.));
    runtime.render(&mut UIRenderContext::new_headless(920, 720, Theme::light()));
    let field = window(&mut runtime)
        .inspector
        .property_field_world_rect("appearance/enabled")
        .unwrap();
    click(&mut runtime, Point::new(field.x + 14., field.y + 14.));
    assert_eq!(
        window(&mut runtime).current_model().sections[0].fields[0].value,
        EditorSettingValue::Bool(true),
        "准入：原设置值必须先真实编辑"
    );
    runtime
}

#[test]
fn settings_footer_save_is_tab_reachable_and_preserves_original_edited_values() {
    for key in [KeyCode::Enter, KeyCode::Space] {
        let mut runtime = fixture();
        let mut search = None;
        visit(runtime.root_mut(), &mut |component| {
            if let Some(input) = component.as_any_mut().downcast_mut::<Input>()
                && input.config.placeholder == t("vscode.settings_search")
            {
                assert!(search.is_none(), "只准一个原设置搜索输入");
                search = Some((
                    input.id(),
                    input.transform.local_rect_to_world(input.local_bounds()),
                ));
            }
        });
        let (start, rect) = search.expect("原设置搜索Input存在");
        click(&mut runtime, Point::new(rect.x + 8., rect.y + 8.));
        assert_eq!(
            runtime.focused(),
            Some(start),
            "必须由原Input真实点击取得焦点"
        );
        let mut reached = vec![start];
        for _ in 0..128 {
            runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
            let current = runtime.focused().expect("原输入保证至少一个焦点目标");
            if current == start {
                break;
            }
            assert!(
                !reached.contains(&current),
                "Tab不能在返回原Input前异常循环"
            );
            reached.push(current);
        }
        assert_eq!(runtime.focused(), Some(start), "原Tab必须在128次内闭环");
        let mut saves: Vec<(ComponentId, usize)> = Vec::new();
        visit(runtime.root_mut(), &mut |component| {
            let Some(registration) = component.focus_registration() else {
                return;
            };
            if let Some(button) = component.as_any_mut().downcast_mut::<Button>() {
                if button.config.text == t("common.save")
                    && !button.config.disabled
                    && !button.config.loading
                {
                    saves.push((registration.id, 0));
                }
            } else if let Some(toolbar) = component.as_any_mut().downcast_mut::<Toolbar>() {
                for (steps, item) in toolbar
                    .accessible_actions()
                    .iter()
                    .filter(|item| !item.disabled)
                    .enumerate()
                {
                    if item.name == t("common.save") || item.tooltip == t("common.save") {
                        saves.push((registration.id, steps));
                    }
                }
            }
        });
        let (save, right_steps) = saves
            .into_iter()
            .find(|(id, _)| reached.contains(id))
            .unwrap_or_else(|| {
                panic!(
                    "目标：原设置保存只有手绘命中，没有真实Tab可达的动作控件；实际Tab={reached:?}"
                )
            });
        for _ in 0..reached.len() {
            if runtime.focused() == Some(save) {
                break;
            }
            runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
        }
        assert_eq!(runtime.focused(), Some(save));
        runtime.dispatch_event(&UiEvent::key_down(KeyCode::Home));
        for _ in 0..right_steps {
            runtime.dispatch_event(&UiEvent::key_down(KeyCode::Right));
        }
        let outcome = runtime.dispatch_event(&UiEvent::key_down(key));
        assert_eq!(
            outcome.application_actions.len(),
            1,
            "保存须且只进入原Apply动作一次"
        );
        assert_eq!(
            outcome.application_actions[0].name,
            EDITOR_SETTINGS_APPLY_ACTION
        );
        let model: EditorSettingsModel =
            serde_json::from_str(outcome.application_actions[0].payload.as_deref().unwrap())
                .unwrap();
        assert_eq!(model.kind, EditorSettingKind::Editor);
        assert_eq!(
            model.sections[0].fields[0].value,
            EditorSettingValue::Bool(true)
        );
        assert_eq!(model.extra_values["future.plugin"]["keep"], "原数据");
        let mut repeated = KeyboardEvent::new(key, KeyboardEventType::Down);
        repeated.repeat = true;
        assert!(
            runtime
                .dispatch_event(&UiEvent::Keyboard(repeated))
                .application_actions
                .is_empty()
        );
        assert!(
            runtime
                .dispatch_event(&UiEvent::key_up(key))
                .application_actions
                .is_empty()
        );
        assert_eq!(
            window(&mut runtime).current_model().sections[0].fields[0].value,
            EditorSettingValue::Bool(true)
        );
    }
}
