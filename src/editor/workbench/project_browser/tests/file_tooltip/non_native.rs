//! 非原生文件不等于未知/不支持；只使用中性文件名，不新建后缀解释表。
use super::*;

#[test]
fn explorer_common_files_show_neutral_file_label_without_claiming_unsupported() {
    for key in ["readme.md", "main.rs", "image.png", "sound.wav"] {
        let mut rt = fixture(PROJECT);
        root(&mut rt).publish_project_directory(EditorProjectDirectoryPage {
            path: "".into(),
            offset: 0,
            total: 1,
            next_offset: None,
            entries: vec![EditorProjectEntry {
                path: key.into(),
                name: key.into(),
                directory: false,
                byte_len: 1,
            }],
        });
        paint(&mut rt, "", crate::editor_light_theme(), 1.);
        move_to(&mut rt, key);
        let title = format!("{PROJECT}/{key} · 文件");
        visible_for(&mut rt, key, &title, crate::editor_light_theme(), 1.);
        rt.dispatch_event(&UiEvent::pointer_leave());
        absent(&mut rt);
        assert!(root(&mut rt).take_host_commands().is_empty());
    }
}
