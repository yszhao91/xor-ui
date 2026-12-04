//! 菜单提示投影当前模式的原绑定，不保存另一套快捷键或改写命令。
use crate::{EditorCommandShortcut, MenuItem};

pub(super) fn apply_current(
    items: &mut [MenuItem],
    bindings: &[EditorCommandShortcut],
    mode: &str,
) {
    for item in items {
        apply(
            &mut item.children,
            &item.key,
            bindings,
            mode,
            item.key == "file",
        );
    }
}

fn apply(
    items: &mut [MenuItem],
    parent: &str,
    bindings: &[EditorCommandShortcut],
    mode: &str,
    clear_unbound: bool,
) {
    for item in items.iter_mut().filter(|item| !item.separator) {
        let command = if item.key.contains('/') {
            item.key.clone()
        } else {
            format!("{parent}/{}", item.key)
        };
        // File未绑定清旧工厂提示；其它领域只覆盖目录中已知命令，保留扩展自带的提示。
        if clear_unbound || bindings.iter().any(|binding| binding.command == command) {
            item.shortcut = EditorCommandShortcut::for_command(bindings, &command, mode)
                .as_ref()
                .map(label);
        }
        apply(&mut item.children, &command, bindings, mode, clear_unbound);
    }
}

fn label(binding: &EditorCommandShortcut) -> String {
    if let Some(hint) = binding.hint {
        return hint.into();
    }
    let prefix = match (binding.ctrl_or_meta, binding.shift) {
        (true, true) => "Ctrl+Shift+",
        (true, false) => "Ctrl+",
        (false, true) => "Shift+",
        (false, false) => "",
    };
    format!("{prefix}{}", binding.key.name())
}
