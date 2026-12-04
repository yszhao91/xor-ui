//! PropertyGrid 真实输入消费者：本地草稿历史与只读复制不制造作者事务。
use super::*;
use crate::{ClipboardCommand, KeyboardEvent, KeyboardEventType, TextEvent, UiRuntime};

fn key(key: KeyCode, ctrl: bool) -> UiEvent {
    UiEvent::Keyboard(KeyboardEvent {
        key,
        ctrl,
        shift: false,
        alt: false,
        meta: false,
        repeat: false,
        event_type: KeyboardEventType::Down,
    })
}
fn grid(runtime: &mut UiRuntime) -> &mut PropertyGrid {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn runtime(item: PropertyGridItem, editable: bool) -> UiRuntime {
    let config = PropertyGridConfig {
        editable,
        ..Default::default()
    };
    let mut runtime = UiRuntime::new(
        PropertyGrid::with_config(
            vec![PropertyGridSection::new("object", "对象", vec![item])],
            config,
        )
        .size(500.0, 200.0),
    );
    runtime
        .root_mut()
        .update_transform(&crate::Transform2D::identity());
    runtime.render(&mut UIRenderContext::new_headless(
        500,
        200,
        crate::Theme::light(),
    ));
    let field = grid(&mut runtime).property_field_rect("value").unwrap();
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(
        field.x + 12.0,
        field.y + field.height / 2.0,
    )));
    runtime.dispatch_event(&UiEvent::pointer_up(Point::new(
        field.x + 12.0,
        field.y + field.height / 2.0,
    )));
    runtime
}

#[test]
fn readonly_text_and_entity_id_copy_without_any_author_action() {
    for (item, editable, expected) in [
        (
            PropertyGridItem::text("value", "路径", "Assets/材质.mat").read_only(true),
            true,
            "Assets/材质.mat",
        ),
        (
            PropertyGridItem::number("value", "实体 ID", 42.0).editor(PropertyEditorKind::Readonly),
            true,
            "42",
        ),
        (
            PropertyGridItem::text("value", "锁定对象", "不可编辑"),
            false,
            "不可编辑",
        ),
    ] {
        let original = item.value.clone();
        let mut runtime = runtime(item, editable);
        assert!(
            grid(&mut runtime)
                .edit
                .as_ref()
                .unwrap()
                .input
                .config
                .read_only
        );
        runtime.dispatch_event(&key(KeyCode::A, true));
        let copy = runtime.dispatch_event(&key(KeyCode::C, true));
        assert_eq!(
            copy.clipboard_commands,
            vec![ClipboardCommand::Write(expected.into())]
        );
        runtime.dispatch_event(&UiEvent::Text(TextEvent::new("不能写入")));
        runtime.dispatch_event(&key(KeyCode::Enter, false));
        assert!(grid(&mut runtime).edit.is_none());
        assert_eq!(grid(&mut runtime).value("value"), Some(&original));
        assert!(grid(&mut runtime).take_action().is_none());
        assert!(grid(&mut runtime).last_error.is_none());
    }
}

#[test]
fn input_undo_changes_only_draft_and_enter_commits_once() {
    let mut runtime = runtime(PropertyGridItem::text("value", "名称", "原始名称"), true);
    runtime.dispatch_event(&key(KeyCode::A, true));
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("新名称")));
    assert_eq!(
        grid(&mut runtime).value("value"),
        Some(&PropertyGridValue::Text("原始名称".into()))
    );
    assert!(grid(&mut runtime).take_action().is_none());
    assert!(runtime.dispatch_event(&key(KeyCode::Z, true)).consumed);
    assert_eq!(
        grid(&mut runtime).edit.as_ref().unwrap().input.value(),
        "原始名称"
    );
    assert!(grid(&mut runtime).take_action().is_none());
    runtime.dispatch_event(&key(KeyCode::Y, true));
    runtime.dispatch_event(&key(KeyCode::Enter, false));
    assert_eq!(
        grid(&mut runtime).value("value"),
        Some(&PropertyGridValue::Text("新名称".into()))
    );
    assert!(matches!(
        grid(&mut runtime).take_action(),
        Some(PropertyGridAction::ValueChanged { .. })
    ));
    assert!(grid(&mut runtime).take_action().is_none());
}

#[test]
fn readonly_property_menu_copy_uses_popup_outside_field_without_committing() {
    let mut runtime = runtime(
        PropertyGridItem::text("value", "路径", "Assets/原值.mat").read_only(true),
        true,
    );
    let field = grid(&mut runtime).property_field_rect("value").unwrap();
    let point = Point::new(field.x + 12.0, field.y + field.height / 2.0);
    runtime.dispatch_event(&UiEvent::pointer(
        point,
        crate::PointerButton::Right,
        crate::PointerPhase::Down,
    ));
    runtime.render(&mut UIRenderContext::new_headless(
        500,
        400,
        crate::Theme::light(),
    ));
    assert!(grid(&mut runtime).property_popup_is_open());
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::End));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter)); // 菜单全选，不提交字段。
    assert!(grid(&mut runtime).edit.is_some());
    runtime.dispatch_event(&UiEvent::pointer(
        point,
        crate::PointerButton::Right,
        crate::PointerPhase::Down,
    ));
    runtime.render(&mut UIRenderContext::new_headless(
        500,
        400,
        crate::Theme::light(),
    ));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Home)); // 只读只有复制/全选可用。
    let result = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert_eq!(
        result.clipboard_commands,
        vec![ClipboardCommand::Write("Assets/原值.mat".into())]
    );
    assert!(grid(&mut runtime).edit.is_some());
    assert!(grid(&mut runtime).take_action().is_none());
}
