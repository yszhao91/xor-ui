//! 本地历史的时间、分支和容量边界，不依赖真实等待。
use super::*;

fn snapshot(text: &str) -> EditSnapshot {
    EditSnapshot {
        text: Arc::from(text),
        cursor: text.graphemes(true).count(),
        selection: None,
        anchor: None,
    }
}

#[test]
fn typing_pause_and_continuous_edit_deadline_create_distinct_undo_groups() {
    let mut history = TextHistory::default();
    let start = Instant::now();
    history.record(snapshot(""), snapshot("a"), EditKind::Typing, start);
    history.record(
        snapshot("a"),
        snapshot("ab"),
        EditKind::Typing,
        start + Duration::from_millis(100),
    );
    assert_eq!(history.undo.len(), 1);
    history.record(
        snapshot("ab"),
        snapshot("abc"),
        EditKind::Typing,
        start + Duration::from_secs(2),
    );
    assert_eq!(history.undo.len(), 2);
    let mut continuous = TextHistory::default();
    for n in 0..16 {
        continuous.record(
            snapshot(&"a".repeat(n)),
            snapshot(&"a".repeat(n + 1)),
            EditKind::Typing,
            start + Duration::from_millis(n as u64 * 400),
        );
    }
    assert_eq!(continuous.undo.len(), 2, "不停输入仍在五秒处建立新撤销组");
}

#[test]
fn item_and_byte_limits_bound_history_and_redo_together() {
    let mut history = TextHistory::default();
    let now = Instant::now();
    for n in 0..100 {
        history.record(
            snapshot(&n.to_string()),
            snapshot(&(n + 1).to_string()),
            EditKind::Atomic,
            now,
        );
    }
    assert_eq!(history.undo.len(), MAX_EDITS);
    while history.undo().is_some() {}
    assert_eq!(history.redo.len(), MAX_EDITS);
    history.record(
        snapshot("100"),
        snapshot(&"a".repeat(MAX_BYTES + 1)),
        EditKind::Atomic,
        now,
    );
    assert!(history.undo.is_empty());
    assert!(history.redo.is_empty());
}
