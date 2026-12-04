use super::*;
use fixture::*;
#[test]
fn runtime_input_lifecycle_inspector_source_sync_commits_the_original_draft_once() {
    let mut source = fixture();
    let original = inspector_draft(&mut source);
    let (request, mut target) = prepare(&mut source, "inspector");
    target.synchronize();
    assert_eq!(source.focused(), Some(original));
    assert!(wb(&mut source).take_inspector_update().is_none());
    publish(&mut source, &mut target, request);
    assert_eq!(source.focused(), None);
    assert_eq!(
        wb(&mut source)
            .state_snapshot()
            .selected_property("position"),
        Some(&crate::InspectorValue::Vector(vec![23.5, 1.5, -4.])),
        "标签移出后原Input失焦仍须经原Grid/Inspector提交合法值"
    );
    assert!(wb(&mut source).take_inspector_update().is_some());
    assert!(
        wb(&mut source).take_inspector_update().is_none(),
        "一次Blur只能产生一次作者事务"
    );
    assert!(!wb(&mut target).read_state(|state| {
        state
            .selected_inspector()
            .property_grid()
            .is_editing_text_field()
    }));
    source.synchronize();
    assert!(wb(&mut source).take_inspector_update().is_none());
}
