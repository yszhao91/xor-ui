//! 原相对菜单键到宿主命令状态的递归投影，状态变化原位更新。
use super::super::super::{EditorMenuItemState, MenuItem};

pub(super) fn apply(items: &mut [MenuItem], states: &[EditorMenuItemState], parent: &str) {
    for item in items {
        if item.separator {
            continue;
        }
        let command = if item.key.contains('/') || parent.is_empty() {
            item.key.clone()
        } else {
            format!("{parent}/{}", item.key)
        };
        if let Some(state) = states.iter().find(|state| state.command == command) {
            item.disabled = state.disabled;
            item.checked = state.checked;
        }
        apply(&mut item.children, states, &command);
    }
}
