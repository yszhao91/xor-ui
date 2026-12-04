//! 真实分类点击后缩到原生允许的窄宽；不注入分类、Focus或Input状态。
use super::*;
use crate::{ComponentId, EditCommand, ImeEvent, Input, KeyCode, TextEvent};

fn visit(component: &mut dyn Component, run: &mut dyn FnMut(&mut dyn Component)) {
    run(component);
    component.visit_children_mut(&mut |child| visit(child, run));
}

fn inputs(runtime: &mut UiRuntime) -> Vec<(ComponentId, Rect, String)> {
    let mut found = Vec::new();
    visit(runtime.root_mut(), &mut |component| {
        if let Some(input) = component.as_any_mut().downcast_mut::<Input>() {
            found.push((
                input.id(),
                input.transform.local_rect_to_world(input.local_bounds()),
                input.config.placeholder.clone(),
            ));
        }
    });
    found
}

fn center(rect: Rect) -> Point {
    Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5)
}

fn gesture(runtime: &mut UiRuntime, point: Point) -> Vec<ApplicationAction> {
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

fn frame(runtime: &mut UiRuntime, width: u32) {
    runtime.render(&mut UIRenderContext::new_headless(
        width,
        720,
        Theme::light(),
    ));
}

fn select_files(runtime: &mut UiRuntime) {
    let area = root(runtime).categories_rect();
    assert!(area.width > 0., "分类必须先实际可见");
    assert!(gesture(runtime, Point::new(area.x + 20., area.y + 65.)).is_empty());
    assert_eq!(
        root(runtime).inspector.settings_category().as_deref(),
        Some("files")
    );
    assert!(
        root(runtime)
            .inspector
            .property_field_rect("appearance/enabled")
            .is_none()
    );
}

fn search(runtime: &mut UiRuntime, query: &str) -> ComponentId {
    let found: Vec<_> = inputs(runtime)
        .into_iter()
        .filter(|(_, _, placeholder)| placeholder == &t("vscode.settings_search"))
        .collect();
    assert_eq!(found.len(), 1, "仅准一个原搜索Input");
    let (id, rect, _) = found[0];
    assert!(gesture(runtime, center(rect)).is_empty());
    assert_eq!(runtime.focused(), Some(id));
    for event in [
        UiEvent::Edit(EditCommand::SelectAll),
        UiEvent::key_down(KeyCode::Backspace),
        UiEvent::Text(TextEvent::new(query)),
    ] {
        assert!(
            runtime
                .dispatch_event(&event)
                .application_actions
                .is_empty()
        );
    }
    assert_eq!(root(runtime).inspector.query(), query);
    id
}

#[test]
fn settings_narrow_hidden_category_does_not_block_original_search() {
    let mut model = model();
    model
        .extra_values
        .insert("plugin.keep".into(), serde_json::json!({"v": 7}));
    let mut runtime = UiRuntime::new(EditorSettingsWindow::new(model, 920., 720.));
    frame(&mut runtime, 920);
    let field = root(&mut runtime)
        .inspector
        .property_field_world_rect("appearance/enabled")
        .unwrap();
    assert!(gesture(&mut runtime, Point::new(field.x + 14., field.y + 14.)).is_empty());
    let edited = root(&mut runtime).current_model();
    assert_eq!(
        edited.sections[0].fields[0].value,
        EditorSettingValue::Bool(true)
    );
    select_files(&mut runtime);
    // 与原App Resized消费相同的set_size；560是原生设置窗实际最小宽度。
    root(&mut runtime).set_size(560., 720.);
    frame(&mut runtime, 560);
    assert_eq!(root(&mut runtime).categories_rect().width, 0.);
    let search_id = search(&mut runtime, "窗口显示偏好");
    let visible = root(&mut runtime)
        .inspector
        .property_field_world_rect("appearance/enabled");
    eprintln!(
        "SETTINGS_NARROW_CATEGORY width=560 query=窗口显示偏好 category={:?} actual_field={visible:?}",
        root(&mut runtime).inspector.settings_category()
    );
    assert!(visible.is_some(), "隐藏分类不得继续排除窄窗真实搜索结果");
    assert!(
        root(&mut runtime)
            .inspector
            .property_field_rect("files/enabled")
            .is_none()
    );
    assert_eq!(runtime.focused(), Some(search_id));
    assert_eq!(root(&mut runtime).current_model(), edited);
    let save = root(&mut runtime).action_rects().1;
    let actions = gesture(&mut runtime, center(save));
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0].name, EDITOR_SETTINGS_APPLY_ACTION);
    let applied: EditorSettingsModel =
        serde_json::from_str(actions[0].payload.as_deref().unwrap()).unwrap();
    assert_eq!(applied, edited, "仍须沿原Apply保留编辑值与未知配置");
    root(&mut runtime).set_size(920., 720.);
    frame(&mut runtime, 920);
    search(&mut runtime, "");
    select_files(&mut runtime);
}

#[test]
fn settings_visible_category_at_exact_breakpoint_keeps_original_filter() {
    let mut runtime = UiRuntime::new(EditorSettingsWindow::new(model(), 920., 720.));
    frame(&mut runtime, 920);
    select_files(&mut runtime);
    let original = root(&mut runtime).current_model();
    root(&mut runtime).set_size(700., 720.);
    frame(&mut runtime, 700);
    assert!(root(&mut runtime).categories_rect().width > 0.);
    search(&mut runtime, "窗口显示偏好");
    assert_eq!(
        root(&mut runtime).inspector.settings_category().as_deref(),
        Some("files")
    );
    assert!(
        root(&mut runtime)
            .inspector
            .property_field_rect("appearance/enabled")
            .is_none()
    );
    let area = root(&mut runtime).categories_rect();
    assert!(gesture(&mut runtime, Point::new(area.x + 20., area.y + 13.)).is_empty());
    assert_eq!(root(&mut runtime).inspector.settings_category(), None);
    assert!(
        root(&mut runtime)
            .inspector
            .property_field_rect("appearance/enabled")
            .is_some()
    );
    assert_eq!(root(&mut runtime).current_model(), original);
}

fn input_state(runtime: &mut UiRuntime, id: ComponentId) -> (String, bool, bool, bool) {
    let mut state = None;
    visit(runtime.root_mut(), &mut |component| {
        if let Some(input) = component.as_any_mut().downcast_mut::<Input>()
            && input.id() == id
        {
            assert!(state.is_none());
            state = Some((
                input.value().into(),
                input.has_ime_preedit(),
                input.can_undo_text(),
                input.can_redo_text(),
            ));
        }
    });
    state.expect("原内联Input实例不得重建或丢失")
}

#[test]
fn settings_narrow_resize_preserves_original_ime_draft_focus_and_history() {
    let mut model = model();
    let field = &mut model.sections[1].fields[0];
    field.key = "name".into();
    field.value = EditorSettingValue::Text("saved".into());
    field.default_value = field.value.clone();
    let mut runtime = UiRuntime::new(EditorSettingsWindow::new(model, 920., 720.));
    frame(&mut runtime, 920);
    select_files(&mut runtime);
    let field = root(&mut runtime)
        .inspector
        .property_field_world_rect("files/name")
        .unwrap();
    assert!(gesture(&mut runtime, center(field)).is_empty());
    frame(&mut runtime, 920);
    let original: Vec<_> = inputs(&mut runtime)
        .into_iter()
        .filter(|(_, _, placeholder)| placeholder != &t("vscode.settings_search"))
        .collect();
    assert_eq!(original.len(), 1, "真实字段只创建一个原Input");
    let (id, rect, _) = original[0];
    assert!(gesture(&mut runtime, center(rect)).is_empty());
    assert_eq!(runtime.focused(), Some(id));
    for event in [
        UiEvent::Edit(EditCommand::SelectAll),
        UiEvent::Text(TextEvent::new("local draft")),
        UiEvent::Ime(ImeEvent::Enabled),
        UiEvent::Ime(ImeEvent::Preedit("pin'yin".into(), Some(7))),
    ] {
        assert!(
            runtime
                .dispatch_event(&event)
                .application_actions
                .is_empty()
        );
    }
    let draft = input_state(&mut runtime, id);
    assert_eq!(draft, ("local draft".into(), true, true, false));
    let authored = root(&mut runtime).current_model();
    assert_eq!(
        authored.sections[1].fields[0].value,
        EditorSettingValue::Text("saved".into())
    );
    root(&mut runtime).set_size(560., 720.);
    assert!(runtime.synchronize().application_actions.is_empty());
    frame(&mut runtime, 560);
    assert_eq!(runtime.focused(), Some(id));
    assert_eq!(input_state(&mut runtime, id), draft);
    assert_eq!(root(&mut runtime).current_model(), authored);
    assert!(
        runtime
            .dispatch_event(&UiEvent::Ime(ImeEvent::Preedit(String::new(), None)))
            .application_actions
            .is_empty()
    );
    assert!(
        runtime
            .dispatch_event(&UiEvent::Ime(ImeEvent::Disabled))
            .application_actions
            .is_empty()
    );
    let save = root(&mut runtime).action_rects().1;
    let actions = gesture(&mut runtime, center(save));
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0].name, EDITOR_SETTINGS_APPLY_ACTION);
    let applied: EditorSettingsModel =
        serde_json::from_str(actions[0].payload.as_deref().unwrap()).unwrap();
    assert_eq!(
        applied.sections[1].fields[0].value,
        EditorSettingValue::Text("local draft".into())
    );
}

#[path = "responsive_category/hidden_edge.rs"]
mod hidden_edge;
