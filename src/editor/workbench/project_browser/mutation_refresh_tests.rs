//! 原成功回执的目录意图/页身份边界；真实Worker顺序另由App纵切覆盖。
use super::super::*;

fn fixture(cut: bool) -> EditorWorkbench {
    let mut workbench = EditorWorkbench::new(1200.0, 800.0);
    workbench.enable_project_browser("事务刷新边界");
    for path in ["", "Clips", "Clips/Loaded", "Clips2", "Other"] {
        workbench.publish_project_directory(EditorProjectDirectoryPage {
            path: path.into(),
            offset: 0,
            total: 0,
            next_offset: None,
            entries: Vec::new(),
        });
    }
    workbench.with_state(|s| {
        let b = &mut s.project_browser;
        b.loading.extend([
            "Clips/Pending".into(),
            "Clips2/Pending".into(),
            "Other/Pending".into(),
        ]);
        b.explorer
            .set_expanded_keys(["Clips", "Clips/Loaded", "Clips/Pending", "Clips2", "Other"]);
        b.selected = Some("Clips/Loaded/a.md".into());
        b.current = "Clips/Loaded".into();
        b.clipboard = Some(("Clips/Loaded/a.md".into(), cut));
        b.hovered = Some("Clips/Loaded/a.md".into());
    });
    workbench
}

#[test]
fn successful_directory_move_requeues_original_intents_without_renaming_cached_facts() {
    for cut in [false, true] {
        let workbench = fixture(cut);
        let unaffected = workbench.read_state(|s| s.project_browser.pages["Clips2"].clone());
        workbench.project_file_path_changed("Clips", Some("Dest/Clips"));
        workbench.read_state(|s| {
            let b = &s.project_browser;
            assert_eq!(
                b.pages.keys().map(String::as_str).collect::<Vec<_>>(),
                ["", "Clips2", "Other"]
            );
            assert!(Arc::ptr_eq(&b.pages["Clips2"], &unaffected));
            assert!(
                !b.pages.contains_key("Dest/Clips"),
                "原源页不能改名冒充目标目录事实"
            );
            assert_eq!(
                b.loading,
                HashSet::from([
                    "Dest/Clips".into(),
                    "Dest/Clips/Loaded".into(),
                    "Dest/Clips/Pending".into(),
                    "Clips2/Pending".into(),
                    "Other/Pending".into(),
                ])
            );
            assert_eq!(
                b.explorer
                    .get_expanded_keys()
                    .into_iter()
                    .collect::<HashSet<_>>(),
                HashSet::from([
                    "Dest/Clips".into(),
                    "Dest/Clips/Loaded".into(),
                    "Dest/Clips/Pending".into(),
                    "Clips2".into(),
                    "Other".into(),
                ])
            );
            assert_eq!(b.current, "Dest/Clips/Loaded");
            assert_eq!(b.selected.as_deref(), Some("Dest/Clips/Loaded/a.md"));
            assert_eq!(
                b.clipboard,
                (!cut).then_some(("Dest/Clips/Loaded/a.md".into(), false))
            );
            assert!(b.hovered.is_none());
        });
        let commands = workbench.take_host_commands();
        assert_eq!(commands.len(), 1);
        assert_eq!(commands[0].key, "project/directory");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(commands[0].payload.as_deref().unwrap())
                .unwrap()["path"],
            "Dest/Clips/Loaded"
        );
    }
}

#[test]
fn successful_directory_delete_drops_only_source_subtree_intents_pages_and_expansion() {
    for cut in [false, true] {
        let workbench = fixture(cut);
        let unaffected = workbench.read_state(|s| s.project_browser.pages["Clips2"].clone());
        workbench.project_file_path_changed("Clips", None);
        workbench.read_state(|s| {
            let b = &s.project_browser;
            assert_eq!(
                b.pages.keys().map(String::as_str).collect::<Vec<_>>(),
                ["", "Clips2", "Other"]
            );
            assert!(Arc::ptr_eq(&b.pages["Clips2"], &unaffected));
            assert_eq!(
                b.loading,
                HashSet::from(["".into(), "Clips2/Pending".into(), "Other/Pending".into()])
            );
            assert_eq!(
                b.explorer
                    .get_expanded_keys()
                    .into_iter()
                    .collect::<HashSet<_>>(),
                HashSet::from(["Clips2".into(), "Other".into()])
            );
            assert!(b.selected.is_none());
            assert!(b.clipboard.is_none());
            assert_eq!(b.current, "");
        });
        let commands = workbench.take_host_commands();
        assert_eq!(commands.len(), 1);
        assert_eq!(commands[0].key, "project/directory");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(commands[0].payload.as_deref().unwrap())
                .unwrap()["path"],
            ""
        );
    }
}
