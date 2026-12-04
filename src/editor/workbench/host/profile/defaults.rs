//! xor-ui 通用编辑工作台的可用默认装配。

use xor_ui::core::SemanticIcon;
use xor_ui::navigation::MenuItem;
use xor_ui::t;

use crate::editor::workbench::model::{SceneToolMode, ToolbarButtonSpec};

pub(super) const TOOLBAR: [ToolbarButtonSpec; 4] = [
    tool(
        "move",
        "editor.tooltip_move",
        SemanticIcon::Move3D,
        SceneToolMode::Move,
    ),
    tool(
        "rotate",
        "editor.tooltip_rotate",
        SemanticIcon::Rotate3D,
        SceneToolMode::Rotate,
    ),
    tool(
        "scale",
        "editor.tooltip_scale",
        SemanticIcon::Scale,
        SceneToolMode::Scale,
    ),
    tool(
        "select",
        "editor.tooltip_select",
        SemanticIcon::Pointer,
        SceneToolMode::Select,
    ),
];

const fn tool(
    key: &'static str,
    tooltip_key: &'static str,
    icon: SemanticIcon,
    mode: SceneToolMode,
) -> ToolbarButtonSpec {
    ToolbarButtonSpec {
        key,
        label: "",
        tooltip_key,
        command_key: None,
        icon,
        width: 28.0,
        tool: Some(mode),
    }
}

pub(super) fn menu_items() -> Vec<MenuItem> {
    vec![
        MenuItem::new("edit", t("editor.edit"))
            .width(54.0)
            .children(vec![
                MenuItem::new("undo", t("editor.undo")),
                MenuItem::new("redo", t("editor.redo")),
                MenuItem::new("duplicate", t("editor.duplicate")),
                MenuItem::new("delete", t("common.delete")),
                MenuItem::new("editor_settings", t("editor.editor_settings")),
            ]),
        MenuItem::new("window", t("editor.window"))
            .width(66.0)
            .children(vec![
                MenuItem::new("hierarchy", t("editor.hierarchy")),
                MenuItem::new("inspector", t("editor.inspector")),
                MenuItem::new("project", t("editor.project")),
                MenuItem::new("console", t("editor.console")),
                MenuItem::new("output_log", t("editor.output_log")),
                MenuItem::new("ai_assistant", t("editor.ai_assistant")),
            ]),
        MenuItem::new("help", t("editor.help"))
            .width(54.0)
            .children(vec![
                MenuItem::new("command_palette", t("editor.command_palette")),
                MenuItem::new("manual", t("editor.manual")),
                MenuItem::new("about", t("editor.about")),
            ]),
    ]
}
