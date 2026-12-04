//! 仅借原产品Profile/目录/作者和原可见子控件几何，不复制目录或命中算法。
use super::*;
use crate::{
    DockLayout, EditorProjectDirectoryPage, EditorProjectEntry, EditorWorkbench,
    EditorWorkbenchProfile, Menu, MenuItem, Tree,
};
use xor_document::NativeKind;

const FILES: [(NativeKind, &str, &str); 4] = [
    (
        NativeKind::EngineeringMaterial,
        "工程材料.xem",
        "native-engineering-material",
    ),
    (NativeKind::Sequence, "时序.xq", "native-sequence"),
    (NativeKind::AudioGraph, "声音.xau", "audio"),
    (NativeKind::Material, "外观.xmt", "material"),
];

#[derive(serde::Serialize)]
pub(super) struct FileGeometry {
    pub path: String,
    pub icon: String,
    pub tree: Rect,
    pub tab: Rect,
}

pub(super) fn workbench_root(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
pub(super) fn center(rect: Rect) -> Point {
    Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5)
}
pub(super) fn workbench(profile: EditorWorkbenchProfile) -> UiRuntime {
    assert!(profile.compact_shell);
    let mut root = EditorWorkbench::new_with_profile(WIDTH as f32, HEIGHT as f32, profile);
    root.enable_project_browser("原生文件图标审查");
    root.publish_project_directory(EditorProjectDirectoryPage {
        path: String::new(),
        offset: 0,
        total: FILES.len(),
        next_offset: None,
        entries: FILES
            .iter()
            .map(|(_, path, _)| EditorProjectEntry {
                path: (*path).into(),
                name: (*path).into(),
                directory: false,
                byte_len: 1,
            })
            .collect(),
    });
    for (kind, path, key) in FILES {
        assert_eq!(kind.info().icon, key);
        root.open_text_document(path, xor_document::create_source(kind, path).unwrap());
        assert_eq!(crate::file_icon_key(path, false, false, false), key);
    }
    root.update_transform(&Transform2D::identity());
    root.layout();
    for (_, path, key) in FILES {
        let tabs = root.all_panels();
        let matches: Vec<_> = tabs
            .iter()
            .filter(|tab| tab.key == format!("text:{path}"))
            .collect();
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].icon.as_deref(), Some(key));
    }
    root.take_host_commands();
    UiRuntime::new(root)
}
pub(super) fn geometry(runtime: &mut UiRuntime) -> Vec<FileGeometry> {
    FILES
        .iter()
        .map(|(_, path, key)| {
            let (mut row, mut tab) = (None, None);
            runtime.root_mut().visit_children_mut(&mut |component| {
                if let Some(tree) = component.as_any_mut().downcast_mut::<Tree>()
                    && let Some(rect) = tree.row_rect_for_key(path)
                {
                    row = Some(rect);
                }
                if let Some(dock) = component.as_any_mut().downcast_mut::<DockLayout>()
                    && let Some(rect) = dock.tab_header_rect(&format!("text:{path}"))
                {
                    tab = Some(dock.transform().local_rect_to_world(rect));
                }
            });
            FileGeometry {
                path: (*path).into(),
                icon: (*key).into(),
                tree: row.expect("原Explorer已注册可见文件行"),
                tab: tab.expect("原中央文件Tab标题几何"),
            }
        })
        .collect()
}
pub(super) fn menu_rect(runtime: &mut UiRuntime, key: &str) -> Rect {
    workbench_root(runtime)
        .menu_command_rect(key)
        .unwrap_or_else(|| panic!("原产品菜单未呈现：{key}"))
}
pub(super) fn click_menu(runtime: &mut UiRuntime, key: &str) {
    let point = center(menu_rect(runtime, key));
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        runtime.dispatch_event(&event);
    }
}
pub(super) fn menu_rows(runtime: &mut UiRuntime) -> Vec<(String, Rect)> {
    FILES
        .iter()
        .map(|(kind, _, expected)| {
            let key = format!(
                "project/new_native/{}",
                kind.info().suffix.trim_start_matches('.')
            );
            let rect = menu_rect(runtime, &key);
            let mut icon = None;
            runtime.root_mut().visit_children_mut(&mut |component| {
                if let Some(menu) = component.as_any_mut().downcast_mut::<Menu>() {
                    let item = find(&menu.items, &key).expect("原菜单持有此实际命令");
                    assert!(!item.disabled);
                    icon = item.icon;
                }
            });
            assert_eq!(icon.expect("原实际菜单图标").key(), *expected);
            assert!(rect.x >= 0.0 && rect.right() <= WIDTH as f32);
            assert!(rect.y >= 0.0 && rect.bottom() <= HEIGHT as f32);
            (key, rect)
        })
        .collect()
}
fn find<'a>(items: &'a [MenuItem], key: &str) -> Option<&'a MenuItem> {
    items.iter().find_map(|item| {
        if item.key == key {
            Some(item)
        } else {
            find(&item.children, key)
        }
    })
}
pub(super) fn verify_menu_factory(profile: EditorWorkbenchProfile) {
    let items = (profile
        .project_creation_menu_factory
        .expect("原App目录工厂"))();
    for (kind, _, key) in FILES {
        let command = format!(
            "project/new_native/{}",
            kind.info().suffix.trim_start_matches('.')
        );
        let item = find(&items, &command).expect("原App导出新建贡献");
        assert_eq!(item.icon.unwrap().key(), key);
        assert!(item.label.contains(&kind.info().suffix));
        assert!(!item.disabled);
    }
}
pub(super) fn verify_sources() -> serde_json::Value {
    let codicons: std::collections::BTreeMap<String, String> = serde_json::from_str(include_str!(
        concat!(env!("CARGO_MANIFEST_DIR"), "/icons/vendor/codicons.json")
    ))
    .unwrap();
    let sources = [
        (
            "native-engineering-material",
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/icons/svg/swatch-book.svg"
            )),
        ),
        (
            "native-sequence",
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/icons/svg/chart-gantt.svg"
            )),
        ),
        ("audio", codicons["unmute"].as_str()),
        (
            "material",
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/icons/svg/palette.svg"
            )),
        ),
    ];
    for (key, svg) in sources {
        let icon = SemanticIcon::from_key(key).expect("已显式安装原候选语义");
        let actual = crate::IconData::from_semantic(icon, 48).unwrap();
        assert!(matches!(actual.icon_type, crate::IconType::Semantic(value) if value == icon));
        assert_eq!(
            actual.pixels,
            crate::IconData::from_svg(svg, 48).unwrap().pixels
        );
    }
    serde_json::json!({"engineering":"icons/svg/swatch-book.svg","sequence":"icons/svg/chart-gantt.svg",
        "audio":"icons/vendor/codicons.json::unmute","material":"icons/svg/palette.svg"})
}
