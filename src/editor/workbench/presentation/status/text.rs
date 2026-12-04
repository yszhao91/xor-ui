//! 文本页右侧显示实际行列、编码、换行和语言，保留宿主性能等指标。
use super::*;
pub(super) fn items(state: &EditorWorkbenchState) -> Option<Vec<StatusBarItem>> {
    state.document_tools.as_ref()?;
    let path = state.active_text_path.as_ref()?;
    let d = state.text_documents.get(path)?;
    let mut items = vec![StatusBarItem::text(
        "document",
        format!(
            "{}{}",
            path.rsplit('/').next().unwrap_or(path),
            if d.input.value() != d.saved {
                " ●"
            } else {
                ""
            }
        ),
    )];
    items.extend(state.host_status_metrics.iter().map(|(id, label, value)| {
        StatusBarItem::metric(id, label, value).min_visible_width(900.0)
    }));
    let (line, column) = d.cursor;
    for (id, text) in [
        (
            "text.cursor",
            if crate::current_language() == crate::Language::En {
                format!("Ln {line}, Col {column}")
            } else {
                format!("行 {line}, 列 {column}")
            },
        ),
        ("text.encoding", "UTF-8".into()),
        (
            "text.eol",
            if d.input.value().contains("\r\n") {
                "CRLF"
            } else {
                "LF"
            }
            .into(),
        ),
        ("text.language", d.language.clone()),
    ] {
        items.push(StatusBarItem::text(id, text).placement(StatusBarItemPlacement::Right));
    }
    Some(items)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn text_status_uses_active_file_and_cursor_without_republishing_body() {
        let mut w = EditorWorkbench::new(1200.0, 800.0);
        w.open_text_document("notes.md", "# 标题\r\n".into());
        w.set_document_tool_contribution(Some(("Markdown".into(), vec![])));
        w.set_text_document_language("notes.md", "markdown");
        let revision = w.text_document_surfaces()[0].revision;
        w.set_text_document_cursor("notes.md", 8, 12);
        w.set_text_document_viewport("notes.md", 250.0, 12.0);
        assert_eq!(
            w.text_document_view_position("notes.md"),
            ((8, 12), (250.0, 12.0))
        );
        assert_eq!(w.text_document_surfaces()[0].revision, revision);
        w.read_state(|s| {
            let values = items(s).unwrap();
            assert!(values.iter().any(|item| item.key == "text.cursor"));
            assert!(!values.iter().any(|item| item.key == "tool"));
        });
    }
}
