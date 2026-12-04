//! 普通文件的属性呈现投影；原Dock/输入缓冲仍是事实来源，不更改场景作者或选区。
use super::*;
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct FileInspector {
    path: String,
    bytes: u64,
    readonly: bool,
}
impl EditorWorkbench {
    pub(super) fn synchronize_file_inspector(&self) {
        let visible = self.visible_tab_keys();
        let model = if visible
            .iter()
            .any(|key| key == "scene" || key.starts_with("document:"))
        {
            None
        } else {
            visible.iter().find_map(|key| {
                if let Some(path) = key.strip_prefix("resource:") {
                    self.read_state(|s| {
                        s.resource_documents.get(path).map(|bytes| FileInspector {
                            path: path.into(),
                            bytes: *bytes,
                            readonly: true,
                        })
                    })
                } else if let Some(path) = key.strip_prefix("text:") {
                    let readonly = self.is_text_document_readonly(path);
                    self.read_state(|s| {
                        s.text_documents.get(path).map(|d| FileInspector {
                            path: path.into(),
                            bytes: d.input.config.value.len() as u64,
                            readonly,
                        })
                    })
                } else {
                    None
                }
            })
        };
        self.with_state(|s| {
            if s.file_inspector != model {
                s.file_inspector = model;
            }
        });
    }
}
pub(super) fn render(ctx: &mut UIRenderContext, rect: Rect, model: &FileInspector) {
    let colors = theme::editor_colors(&ctx.theme);
    ctx.push_clip(rect);
    ctx.draw_icon_key(
        &crate::file_icon_key(
            &model.path,
            false,
            false,
            ctx.theme.colors.text_primary[0] < 0.5,
        ),
        Point::new(rect.x + 12., rect.y + 16.),
        24.,
        colors.text,
    );
    panels::drawing::draw_label(
        ctx,
        &t("editor.file.properties"),
        rect.x + 48.,
        rect.y + 30.,
        14.,
        colors.text,
    );
    panels::drawing::draw_label(
        ctx,
        &model.path,
        rect.x + 12.,
        rect.y + 66.,
        12.,
        colors.text,
    );
    panels::drawing::draw_label(
        ctx,
        &format!(
            "{} B · {}",
            model.bytes,
            t(if model.readonly {
                "editor.file.readonly"
            } else {
                "editor.file.buffer"
            })
        ),
        rect.x + 12.,
        rect.y + 94.,
        12.,
        colors.subtle_text,
    );
    ctx.pop_clip();
}

#[test]
fn file_properties_follow_visible_resource_or_text_and_restore_original_scene_context() {
    let mut w = EditorWorkbench::new(1280., 800.);
    let selected = w.selected_entity_ids();
    w.set_scene_documents(EditorSceneDocumentModel {
        active_id: "level".into(),
        documents: vec![EditorSceneDocument::new("level", "关卡", "Main.xs", false)],
        ..Default::default()
    });
    w.layout();
    w.open_resource_document("Media/Unknown.bin", 7);
    w.synchronize_file_inspector();
    assert!(w.read_state(|s| {
        s.file_inspector
            .as_ref()
            .is_some_and(|m| m.readonly && m.bytes == 7 && m.path == "Media/Unknown.bin")
    }));
    w.open_text_document("notes.md", "中文".into());
    w.synchronize_file_inspector();
    assert!(w.read_state(|s| {
        s.file_inspector
            .as_ref()
            .is_some_and(|m| !m.readonly && m.bytes == 6 && m.path == "notes.md")
    }));
    w.activate_panel_tab("document:level");
    w.synchronize_file_inspector();
    assert!(w.read_state(|s| s.file_inspector.is_none()));
    assert_eq!(w.selected_entity_ids(), selected);
}
