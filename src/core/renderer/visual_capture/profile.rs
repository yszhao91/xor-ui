//! 读取产品导出的纯视觉数据；只用于显式测试，不依赖任何产品代码。
use crate::{EditorWorkbenchProfile, MenuItem, SceneToolMode, SemanticIcon, ToolbarButtonSpec};
use serde_json::Value;
use std::sync::OnceLock;

static MENUS: OnceLock<Vec<MenuItem>> = OnceLock::new();
static CREATION_MENUS: OnceLock<Vec<MenuItem>> = OnceLock::new();

fn creation_menus() -> Vec<MenuItem> {
    CREATION_MENUS.get().expect("先装配产品配置").clone()
}

fn menus() -> Vec<MenuItem> {
    MENUS.get().expect("先装配产品配置").clone()
}
fn text(value: &Value) -> &'static str {
    Box::leak(value.as_str().unwrap().to_string().into_boxed_str())
}

fn menu(value: &Value) -> MenuItem {
    let mut item = MenuItem::new(
        value["key"].as_str().unwrap(),
        value["label"].as_str().unwrap(),
    );
    item.icon = serde_json::from_value::<Option<SemanticIcon>>(value["icon"].clone()).unwrap();
    item.shortcut = value["shortcut"].as_str().map(str::to_string);
    item.width = value["width"].as_f64().map(|v| v as f32);
    item.disabled = value["disabled"].as_bool().unwrap();
    item.separator = value["separator"].as_bool().unwrap_or(false);
    item.checked = value["checked"].as_bool().unwrap_or(false);
    item.danger = value["danger"].as_bool().unwrap_or(false);
    item.children = value["children"]
        .as_array()
        .unwrap()
        .iter()
        .map(menu)
        .collect();
    item
}

fn toolbar(value: &Value) -> &'static [ToolbarButtonSpec] {
    // Profile 的静态借用只存活于测试进程；数据不进入生产对象或布局文件。
    Box::leak(
        value
            .as_array()
            .unwrap()
            .iter()
            .map(|spec| ToolbarButtonSpec {
                key: text(&spec["key"]),
                label: text(&spec["label"]),
                tooltip_key: text(&spec["tooltip_key"]),
                command_key: if spec["command_key"].is_null() {
                    None
                } else {
                    Some(text(&spec["command_key"]))
                },
                icon: serde_json::from_value(spec["icon"].clone()).unwrap(),
                width: spec["width"].as_f64().unwrap() as f32,
                tool: match spec["tool"].as_str() {
                    None => None,
                    Some("Move") => Some(SceneToolMode::Move),
                    Some("Rotate") => Some(SceneToolMode::Rotate),
                    Some("Scale") => Some(SceneToolMode::Scale),
                    Some("Rect") => Some(SceneToolMode::Rect),
                    Some("Select") => Some(SceneToolMode::Select),
                    Some(mode) => panic!("不支持的产品工具视觉配置：{mode}"),
                },
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    )
}

pub(super) fn load(folder: &str) -> EditorWorkbenchProfile {
    let value: Value = serde_json::from_slice(
        &std::fs::read(std::path::Path::new(folder).join("product-profile.json"))
            .expect("先运行产品配置导出测试"),
    )
    .unwrap();
    assert_eq!(value["schema_version"], 1);
    assert_eq!(value["scene_profile"], "Scene3D");
    MENUS
        .set(value["menu"].as_array().unwrap().iter().map(menu).collect())
        .unwrap();
    CREATION_MENUS
        .set(
            value["project_creation_menu"]
                .as_array()
                .map(|items| items.iter().map(menu).collect())
                .unwrap_or_default(),
        )
        .unwrap();
    let mut profile = EditorWorkbenchProfile {
        id: text(&value["id"]),
        brand_title: text(&value["brand_title"]),
        brand_subtitle: text(&value["brand_subtitle"]),
        brand_width: value["brand_width"].as_f64().unwrap() as f32,
        toolbar_compact: toolbar(&value["compact"]),
        toolbar_wide: toolbar(&value["wide"]),
        toolbar_compact_breakpoint: value["compact_breakpoint"].as_f64().unwrap() as f32,
        menu_factory: Some(menus),
        project_creation_menu_factory: Some(creation_menus),
        runtime_toggle_fallback_key: None,
        ..EditorWorkbenchProfile::default()
    };
    macro_rules! flags { ($($key:ident),+) => {$( if let Some(v)=value[stringify!($key)].as_bool(){profile.$key=v;} )+}; }
    flags!(
        compact_shell,
        grouped_toolbar,
        show_edit_mode_stack,
        custom_window_chrome,
        terminal_enabled
    );
    fn keys(v: &Value) -> &'static [&'static str] {
        Box::leak(
            v.as_array()
                .unwrap()
                .iter()
                .map(text)
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        )
    }
    for (v, target) in [
        ("sidebar_panel_keys", &mut profile.sidebar_panel_keys),
        ("menu_bar_keys", &mut profile.menu_bar_keys),
        ("tool_shelf_menu_keys", &mut profile.tool_shelf_menu_keys),
    ] {
        if value[v].is_array() {
            *target = keys(&value[v]);
        }
    }
    let layout = &value["layout"];
    macro_rules! numbers {($($key:ident),+) => {$( if let Some(v)=layout[stringify!($key)].as_f64(){profile.layout.$key=v as f32;} )+}; }
    numbers!(
        hierarchy_min_width,
        hierarchy_max_width,
        hierarchy_max_ratio,
        inspector_fraction,
        inspector_min_width,
        inspector_max_width,
        scene_ratio
    );
    macro_rules! layout_flags {($($key:ident),+) => {$( if let Some(v)=layout[stringify!($key)].as_bool(){profile.layout.$key=v;} )+}; }
    layout_flags!(
        show_tool_shelf,
        sidebar_function_tabs,
        start_bottom_panel_open
    );
    profile.interaction.runtime_controls = true;
    profile.scene.canvas_profile = crate::CanvasRenderProfile::Scene3D;
    profile.scene.show_reference_overlay = value["reference_overlay"].as_bool().unwrap();
    profile
}
