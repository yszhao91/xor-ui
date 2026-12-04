//! 原Grid/Input两阶段焦点均使用原Edit能力、历史及剪贴板。
use super::*;
use crate::core::ClipboardEvent;
use crate::{ClipboardCommand, EditCommand, EventCtx, Theme, Transform2D, UiRuntime};

fn grid(runtime: &mut UiRuntime) -> &mut PropertyGrid {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn fixture(input_focus: bool, readonly: bool) -> UiRuntime {
    let mut item = PropertyGridItem::text("value", "字段", "A你B");
    item.read_only = readonly;
    let root = PropertyGrid::new(vec![PropertyGridSection::new("s", "分组", vec![item])])
        .size(560., 220.)
        .position(20., 30.);
    let mut runtime = UiRuntime::new(root);
    runtime
        .root_mut()
        .update_transform(&Transform2D::identity());
    runtime.render(&mut UIRenderContext::new_headless(620, 320, Theme::light()));
    let bounds = {
        let root = grid(&mut runtime);
        root.transform
            .local_rect_to_world(root.property_field_rect("value").unwrap())
    };
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        bounds.x + bounds.width / 2.,
        bounds.y + bounds.height / 2.,
    )));
    let grid_id = grid(&mut runtime).id;
    assert_eq!(
        runtime.focused(),
        Some(grid_id),
        "初次Input仍由原Grid承接焦点"
    );
    if input_focus {
        let (id, bounds) = {
            let input = &grid(&mut runtime).edit.as_ref().unwrap().input;
            (
                input.id(),
                input.transform().local_rect_to_world(input.local_bounds()),
            )
        };
        let point = Point::new(bounds.x + bounds.width / 2., bounds.y + bounds.height / 2.);
        for event in [
            UiEvent::pointer_down(point),
            UiEvent::pointer_up(point),
            UiEvent::pointer_click(point),
        ] {
            runtime.dispatch_event(&event);
        }
        assert_eq!(runtime.focused(), Some(id), "随后真实Input指针完成原FM交接");
    }
    runtime
}
fn value(runtime: &mut UiRuntime) -> String {
    grid(runtime).edit.as_ref().unwrap().input.value().into()
}
fn no_author_change(runtime: &mut UiRuntime) {
    assert_eq!(
        grid(runtime).value("value"),
        Some(&PropertyGridValue::Text("A你B".into()))
    );
    assert!(grid(runtime).take_action().is_none());
}

#[test]
fn property_grid_edit_route_select_all_copy_preserve_original_input_and_author_in_both_focus_phases()
 {
    for input_focus in [false, true] {
        let mut runtime = fixture(input_focus, false);
        let original = grid(&mut runtime).edit.as_ref().unwrap().input.id();
        runtime.dispatch_event(&UiEvent::Edit(EditCommand::SelectAll));
        assert_eq!(
            grid(&mut runtime)
                .edit
                .as_ref()
                .unwrap()
                .input
                .selected_text()
                .as_deref(),
            Some("A你B")
        );
        let result = runtime.dispatch_event(&UiEvent::Edit(EditCommand::Copy));
        assert_eq!(
            result.clipboard_commands,
            vec![ClipboardCommand::Write("A你B".into())]
        );
        assert_eq!(
            grid(&mut runtime).edit.as_ref().unwrap().input.id(),
            original
        );
        assert!(grid(&mut runtime).text_edit_state().unwrap().copy);
        no_author_change(&mut runtime);
    }
}

#[test]
fn property_grid_edit_route_cut_paste_undo_redo_use_original_input_history_and_host_clipboard() {
    for input_focus in [false, true] {
        let mut runtime = fixture(input_focus, false);
        runtime.dispatch_event(&UiEvent::Edit(EditCommand::SelectAll));
        let cut = runtime.dispatch_event(&UiEvent::Edit(EditCommand::Cut));
        assert_eq!(
            cut.clipboard_commands,
            vec![ClipboardCommand::Write("A你B".into())]
        );
        assert_eq!(value(&mut runtime), "");
        runtime.dispatch_event(&UiEvent::Edit(EditCommand::Undo));
        assert_eq!(value(&mut runtime), "A你B");
        runtime.dispatch_event(&UiEvent::Edit(EditCommand::Redo));
        assert_eq!(value(&mut runtime), "");
        let paste = runtime.dispatch_event(&UiEvent::Edit(EditCommand::Paste));
        assert_eq!(paste.clipboard_commands, vec![ClipboardCommand::Read]);
        runtime.dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Paste("新值".into())));
        assert_eq!(value(&mut runtime), "新值");
        runtime.dispatch_event(&UiEvent::Edit(EditCommand::Undo));
        assert_eq!(value(&mut runtime), "");
        no_author_change(&mut runtime);
    }
}

#[test]
fn property_grid_edit_route_readonly_uses_original_copy_and_disables_mutation_without_fallback() {
    for input_focus in [false, true] {
        let mut runtime = fixture(input_focus, true);
        runtime.dispatch_event(&UiEvent::Edit(EditCommand::SelectAll));
        let copy = runtime.dispatch_event(&UiEvent::Edit(EditCommand::Copy));
        assert_eq!(
            copy.clipboard_commands,
            vec![ClipboardCommand::Write("A你B".into())]
        );
        for command in [
            EditCommand::Cut,
            EditCommand::Paste,
            EditCommand::Undo,
            EditCommand::Redo,
            EditCommand::Delete,
        ] {
            let outcome = runtime.dispatch_event(&UiEvent::Edit(command));
            assert!(outcome.clipboard_commands.is_empty());
            assert_eq!(value(&mut runtime), "A你B");
        }
        no_author_change(&mut runtime);
    }
}

#[test]
fn property_grid_edit_route_unqualified_context_cannot_edit_even_when_original_input_has_private_focus()
 {
    let mut runtime = fixture(true, false);
    let original = grid(&mut runtime).edit.as_ref().unwrap().input.id();
    let mut foreign = EventCtx::default();
    for command in [
        EditCommand::SelectAll,
        EditCommand::Cut,
        EditCommand::Paste,
        EditCommand::Undo,
        EditCommand::Delete,
    ] {
        Component::handle_event(grid(&mut runtime), &mut foreign, &UiEvent::Edit(command));
        assert_eq!(value(&mut runtime), "A你B");
        assert_eq!(
            grid(&mut runtime).edit.as_ref().unwrap().input.selection(),
            None
        );
        assert_eq!(
            grid(&mut runtime).edit.as_ref().unwrap().input.id(),
            original
        );
    }
    assert_eq!(runtime.focused(), Some(original));
    no_author_change(&mut runtime);
}
