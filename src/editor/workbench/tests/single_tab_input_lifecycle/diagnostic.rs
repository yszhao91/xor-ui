//! After四角对照区分原正常编辑、共享文件属性投影干扰和同UUID普通事件。
use super::*;
use crate::{Component, ComponentId, Input, UiRuntime};
use fixture::*;

#[derive(Debug, Clone, PartialEq, Eq)]
struct InputProbe {
    id: ComponentId,
    value: String,
    focused: bool,
    ime: bool,
    generation: u64,
    undo: bool,
    selection: Option<(usize, usize)>,
}
fn find_input(component: &mut dyn Component, id: ComponentId) -> Option<InputProbe> {
    if let Some(input) = component.as_any_mut().downcast_mut::<Input>()
        && input.id() == id
    {
        return Some(InputProbe {
            id,
            value: input.value().into(),
            focused: input.focused,
            ime: input.has_ime_preedit(),
            generation: input.content_generation(),
            undo: input.can_undo_text(),
            selection: input.selection(),
        });
    }
    let mut found = None;
    component.visit_children_mut(&mut |child| {
        if found.is_none() {
            found = find_input(child, id);
        }
    });
    found
}
fn original_input(runtime: &mut UiRuntime, id: ComponentId) -> InputProbe {
    wb(runtime).with_state(|state| {
        find_input(state.selected_inspector_mut(), id)
            .expect("原内联Input仍存在，不能被提前提交销毁")
    })
}
fn start() -> (UiRuntime, ComponentId) {
    let mut source = fixture();
    let original = inspector_draft(&mut source);
    source.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Enabled));
    source.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Preedit(
        "pin".into(),
        Some(3),
    )));
    let input = original_input(&mut source, original);
    assert_eq!(input.value, "23.5");
    assert!(input.focused && input.ime && input.undo);
    assert!(!wb(&mut source).read_state(|state| state.selected_inspector().session().can_undo()));
    (source, original)
}
fn text_only(source: &mut UiRuntime) -> UiRuntime {
    wb(source).open_text_document("foreign.md", "独立文件".into());
    let (request, mut other) = prepare(source, "text:foreign.md");
    publish(source, &mut other, request);
    assert_eq!(other.focused(), None);
    other
}
fn continue_original(source: &mut UiRuntime, original: ComponentId) {
    let before = original_input(source, original);
    source.dispatch_event(&UiEvent::Text(crate::TextEvent::new("6")));
    eprintln!(
        "source continuation: FM={:?}; original={:?}; file_projection={}",
        source.focused(),
        wb(source).with_state(|state| find_input(state.selected_inspector_mut(), original)),
        wb(source).read_state(|state| state.file_inspector.is_some())
    );
    assert_eq!(
        source.focused(),
        Some(original),
        "另一窗口投影不能撤掉源原FM目标"
    );
    let after = original_input(source, original);
    assert_eq!(after.value, "23.56");
    assert_eq!(after.id, before.id);
    assert!(after.generation > before.generation);
    assert!(after.focused && after.undo);
    assert_eq!(
        wb(source).state_snapshot().selected_property("position"),
        Some(&crate::InspectorValue::Vector(vec![12., 1.5, -4.]))
    );
    assert!(
        wb(source).take_inspector_update().is_none(),
        "普通Text仍是原草稿，不能变领域事务"
    );
    assert!(!wb(source).read_state(|state| state.selected_inspector().session().can_undo()));
    source.dispatch_event(&UiEvent::Ime(crate::ImeEvent::Disabled));
    source.dispatch_event(&UiEvent::Edit(crate::EditCommand::Undo));
    assert_eq!(
        original_input(source, original).value,
        "23.5",
        "原输入历史仍接受同Runtime Undo"
    );
    assert!(wb(source).take_inspector_update().is_none());
}

#[test]
fn single_tab_lifecycle_diagnostic_raw_foreign_blur_preserves_actual_original_input_snapshot() {
    let (mut source, original) = start();
    let mut other = text_only(&mut source);
    let before = original_input(&mut source, original);
    other.dispatch_event(&UiEvent::Window(crate::WindowEvent::Unfocused));
    assert_eq!(
        original_input(&mut source, original),
        before,
        "外窗Unfocus不清原Input"
    );
    other.dispatch_event(&UiEvent::Blur(crate::BlurEvent {
        target_id: original.to_string(),
    }));
    assert_eq!(source.focused(), Some(original));
    assert_eq!(
        original_input(&mut source, original),
        before,
        "同UUID rawBlur立即前后完全相同"
    );
    assert!(wb(&mut source).take_inspector_update().is_none());
}

#[test]
fn single_tab_lifecycle_diagnostic_source_alone_text_is_draft_not_live_commit() {
    let (mut source, original) = start();
    continue_original(&mut source, original);
}

#[test]
fn single_tab_lifecycle_diagnostic_foreign_without_raw_blur_same_text_keeps_original_focus_and_draft()
 {
    let (mut source, original) = start();
    let mut other = text_only(&mut source);
    let before = original_input(&mut source, original);
    other.dispatch_event(&UiEvent::Window(crate::WindowEvent::Unfocused));
    assert_eq!(original_input(&mut source, original), before);
    continue_original(&mut source, original);
}

#[test]
fn single_tab_lifecycle_diagnostic_foreign_with_raw_blur_same_text_keeps_original_focus_and_draft()
{
    let (mut source, original) = start();
    let mut other = text_only(&mut source);
    let before = original_input(&mut source, original);
    other.dispatch_event(&UiEvent::Window(crate::WindowEvent::Unfocused));
    other.dispatch_event(&UiEvent::Blur(crate::BlurEvent {
        target_id: original.to_string(),
    }));
    assert_eq!(original_input(&mut source, original), before);
    continue_original(&mut source, original);
}
