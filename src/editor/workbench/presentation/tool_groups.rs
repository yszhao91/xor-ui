//! 菜单与模式共享同一命令时保留producer的显式分组，不生成身份或复制动作。
use super::*;
use crate::CommandPaletteItem;

pub(super) fn apply_declared_groups(
    commands: &mut [CommandPaletteItem],
    mode: &SceneEditModeDescriptor,
) {
    let mut declared = std::collections::HashMap::new();
    for tool in mode.contributed_tools() {
        if tool.group_id().is_some_and(|id| !id.trim().is_empty()) {
            // 与原去重顺序一致：同命令以首个贡献为准，不让后定义串改组身份。
            declared.entry(tool.command_key()).or_insert(tool);
        }
    }
    for command in commands {
        let Some(tool) = declared.get(command.action_id.as_str()) else {
            continue;
        };
        command.tooltip = Some(tool.tooltip_text().to_owned());
        command.group_id = tool.group_id().map(str::to_owned);
        command.group = if tool.group_label().is_empty() {
            mode.label().into()
        } else {
            tool.group_label().into()
        };
        command.group_style = tool.group_style();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SemanticIcon as I, ToolbarGroupStyle as S};
    #[test]
    fn duplicate_menu_command_keeps_original_route_eligibility_and_explicit_producer_group() {
        let mut commands = vec![
            CommandPaletteItem::new("modeling/face_offset", "偏移面")
                .icon(I::Offset)
                .shortcut("O")
                .disabled(true)
                .group_id("menu:features/direct"),
        ];
        let mode =
            SceneEditModeDescriptor::new(SceneEditModeId::new("direct"), "直接建模", I::Mesh)
                .tools([SceneEditToolDescriptor::new(
                    "face_offset",
                    "偏移面",
                    "modeling/face_offset",
                    I::Offset,
                )
                .tool_group("cad.direct.faces", "直接建模", S::IconsOnly)]);
        apply_declared_groups(&mut commands, &mode);
        assert_eq!(commands.len(), 1);
        assert_eq!(commands[0].action_id, "modeling/face_offset");
        assert!(commands[0].disabled);
        assert_eq!(commands[0].shortcut.as_deref(), Some("O"));
        assert_eq!(commands[0].icon, Some(I::Offset));
        assert_eq!(commands[0].group_id.as_deref(), Some("cad.direct.faces"));
        assert_eq!(commands[0].group_style, S::IconsOnly);
    }
    #[test]
    fn legacy_plugin_title_never_overrides_original_menu_stable_identity() {
        let mut commands =
            vec![CommandPaletteItem::new("plugin/action", "旧工具").group_id("menu:plugin")];
        let mode =
            SceneEditModeDescriptor::new(SceneEditModeId::new("plugin"), "插件", I::Extensions)
                .tools([SceneEditToolDescriptor::new(
                    "old",
                    "旧工具",
                    "plugin/action",
                    I::Pointer,
                )
                .group("翻译标题")]);
        apply_declared_groups(&mut commands, &mode);
        assert_eq!(commands[0].group_id.as_deref(), Some("menu:plugin"));
    }
}
