//! 原菜单到命令描述的唯一投影，命令面板与工具库共用。
#[cfg(test)]
use crate::core::{Component, EventCtx, KeyCode, UiEvent};
use crate::editor::workbench::{EditorCommandShortcut, MenuItem};
use crate::navigation::CommandPaletteItem;

pub(in crate::editor::workbench) fn append_menu_commands(
    output: &mut Vec<CommandPaletteItem>,
    group_label: &str,
    parent_path: &str,
    children: &[MenuItem],
    shortcuts: &[EditorCommandShortcut],
    mode: &str,
) {
    for child in children {
        if child.separator {
            continue;
        }
        let action_id = if child.key.contains('/') {
            child.key.clone()
        } else {
            format!("{parent_path}/{}", child.key)
        };
        if !child.children.is_empty() {
            let breadcrumb = format!("{group_label} › {}", child.label);
            append_menu_commands(
                output,
                &breadcrumb,
                &action_id,
                &child.children,
                shortcuts,
                mode,
            );
            continue;
        }
        let mut item = CommandPaletteItem::new(&action_id, &child.label)
            .group(group_label)
            .group_id(format!("menu:{parent_path}"))
            .keywords([child.key.clone(), parent_path.to_string()])
            .disabled(child.disabled);
        if let Some(icon) = child.icon {
            item = item.icon(icon);
        }
        if let Some(binding) = EditorCommandShortcut::for_command(shortcuts, &action_id, mode) {
            item = item.shortcut(shortcut_label(binding));
        } else if !shortcuts.iter().any(|binding| binding.command == action_id)
            && let Some(hint) = &child.shortcut
        {
            item = item.shortcut(hint);
        }
        output.push(item);
    }
}

pub(in crate::editor::workbench) fn shortcut_label(value: EditorCommandShortcut) -> String {
    if let Some(hint) = value.hint {
        return hint.into();
    }
    let mut parts = Vec::new();
    if value.ctrl_or_meta {
        parts.push("Ctrl/Cmd".to_string());
    }
    if value.shift {
        parts.push("Shift".to_string());
    }
    parts.push(value.key.name().to_string());
    parts.join("+")
}

#[cfg(test)]
mod menu_projection_tests {
    use super::*;
    #[test]
    fn menu_projection_uses_current_mode_for_actual_shelf_and_ribbon_shortcut() {
        let bindings = [
            EditorCommandShortcut::new(KeyCode::Space, "scene/select").in_modes(&["direct"]),
            EditorCommandShortcut::new(KeyCode::Q, "scene/select"),
        ];
        for (mode, expected) in [("direct", "Space"), ("object", "Q")] {
            let mut output = Vec::new();
            append_menu_commands(
                &mut output,
                "场景",
                "scene",
                &[MenuItem::new("select", "选择")],
                &bindings,
                mode,
            );
            assert_eq!(output[0].shortcut.as_deref(), Some(expected));
        }
    }
    #[test]
    fn palette_ignores_separators_and_preserves_absolute_key_and_disabled_state() {
        let mut output = Vec::new();
        append_menu_commands(
            &mut output,
            "Assets",
            "assets",
            &[
                MenuItem::separator(),
                MenuItem::new("create_material", "Material").disabled(true),
                MenuItem::new("group", "Group").children(vec![MenuItem::new("view/lit", "Lit")]),
            ],
            &[],
            "object",
        );
        assert_eq!(output.len(), 2);
        assert_eq!(output[0].action_id, "assets/create_material");
        assert!(output[0].disabled);
        assert_eq!(output[1].action_id, "view/lit");
        assert_eq!(output[1].group, "Assets › Group");
    }

    #[test]
    fn numeric_menu_commands_keep_setting_breadcrumb_and_do_not_displace_shortcut_commands() {
        let mut output = Vec::new();
        append_menu_commands(
            &mut output,
            "场景",
            "scene",
            &[
                MenuItem::new("lighting", "光照环境").children(vec![
                    MenuItem::new("exposure", "曝光").children(vec![
                        MenuItem::new("low", "0.1").icon(crate::core::SemanticIcon::Search),
                        MenuItem::new("medium", "0.5"),
                    ]),
                ]),
                MenuItem::new("save", "保存场景"),
            ],
            &[EditorCommandShortcut::command(
                KeyCode::S,
                false,
                "scene/save",
            )],
            "object",
        );
        assert_eq!(output[0].group, "场景 › 光照环境 › 曝光");
        assert_eq!(output[0].action_id, "scene/lighting/exposure/low");
        assert_eq!(output[0].icon, Some(crate::core::SemanticIcon::Search));
        let mut palette = crate::CommandPalette::new(output);
        palette.open();
        Component::handle_event(
            &mut palette,
            &mut EventCtx::default(),
            &UiEvent::key_down(KeyCode::Enter),
        );
        assert_eq!(palette.take_invoked_action().as_deref(), Some("scene/save"));
        palette.set_query("曝光");
        palette.open();
        Component::handle_event(
            &mut palette,
            &mut EventCtx::default(),
            &UiEvent::key_down(KeyCode::Enter),
        );
        assert_eq!(
            palette.take_invoked_action().as_deref(),
            Some("scene/lighting/exposure/low")
        );
    }
}
