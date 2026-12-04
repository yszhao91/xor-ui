//! 仅特定行为合同声明的宿主菜单和工具栏，不改变通用默认夹具。

use super::*;
use xor_ui::core::SemanticIcon;

fn file_menu() -> Vec<MenuItem> {
    vec![MenuItem::new("file", "File").width(64.0).children(vec![
        MenuItem::new("new_project_3d", "New 3D project"),
        MenuItem::new("new_project_2d", "New 2D project"),
        MenuItem::new("open_project", "Open project"),
    ])]
}

pub(in crate::editor::workbench) fn reference_menu_workbench(
    width: f32,
    height: f32,
) -> EditorWorkbench {
    super::reference_workbench_with_profile(
        width,
        height,
        EditorWorkbenchProfile {
            menu_factory: Some(file_menu),
            ..EditorWorkbenchProfile::default()
        },
    )
}

const fn tool(key: &'static str, icon: SemanticIcon, mode: SceneToolMode) -> ToolbarButtonSpec {
    ToolbarButtonSpec {
        key,
        label: "",
        tooltip_key: key,
        command_key: None,
        icon,
        width: 28.0,
        tool: Some(mode),
    }
}

const fn runtime(key: &'static str, icon: SemanticIcon) -> ToolbarButtonSpec {
    ToolbarButtonSpec {
        key,
        label: "",
        tooltip_key: key,
        command_key: None,
        icon,
        width: 28.0,
        tool: None,
    }
}

const COMPACT: [ToolbarButtonSpec; 7] = [
    tool("move", SemanticIcon::Move3D, SceneToolMode::Move),
    tool("rotate", SemanticIcon::Rotate3D, SceneToolMode::Rotate),
    tool("scale", SemanticIcon::Scale, SceneToolMode::Scale),
    tool("rect", SemanticIcon::Pointer, SceneToolMode::Rect),
    runtime("play", SemanticIcon::Play),
    runtime("pause", SemanticIcon::Pause),
    runtime("step", SemanticIcon::Step),
];
const WIDE: [ToolbarButtonSpec; 8] = [
    COMPACT[0],
    COMPACT[1],
    COMPACT[2],
    COMPACT[3],
    tool("line", SemanticIcon::Pointer, SceneToolMode::Line),
    COMPACT[4],
    COMPACT[5],
    COMPACT[6],
];

/// 运行控制合同必须显式声明宿主按钮与运行权限，通用默认工作台不承载游戏播放语义。
pub(in crate::editor::workbench) fn reference_runtime_profile() -> EditorWorkbenchProfile {
    EditorWorkbenchProfile {
        toolbar_compact: &COMPACT,
        toolbar_wide: &WIDE,
        interaction: EditorWorkbenchInteractionProfile {
            runtime_controls: true,
            ..EditorWorkbenchInteractionProfile::default()
        },
        ..EditorWorkbenchProfile::default()
    }
}

pub(in crate::editor::workbench::tests) fn reference_toolbar_workbench(
    width: f32,
    height: f32,
) -> EditorWorkbench {
    super::reference_workbench_with_profile(
        width,
        height,
        EditorWorkbenchProfile {
            toolbar_compact: &COMPACT,
            toolbar_wide: &WIDE,
            ..EditorWorkbenchProfile::default()
        },
    )
}

/// 从当前菜单模型和宿主品牌尺寸求真实根槽位，不依赖旧产品固定像素。
pub(in crate::editor::workbench) fn menu_root_rect(
    workbench: &mut EditorWorkbench,
    key: &str,
) -> Rect {
    workbench.synchronize_menu_model();
    workbench.menu.command_rect(key).expect("测试菜单真实根项")
}

/// 使用原菜单的可见行几何，分隔线、滚动和级联不会产生另一套测试布局。
pub(in crate::editor::workbench) fn menu_leaf_rect(
    workbench: &mut EditorWorkbench,
    root_key: &str,
    leaf_key: &str,
) -> Rect {
    workbench.synchronize_menu_model();
    let command = if leaf_key.contains('/') {
        leaf_key.to_string()
    } else {
        format!("{root_key}/{leaf_key}")
    };
    workbench
        .menu
        .command_rect(&command)
        .expect("测试菜单真实可见叶子")
}
