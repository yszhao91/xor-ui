//! Explorer分支键复用原选区/Tree/目录页；不制造另一棵导航树或访问磁盘。
use super::*;

impl EditorWorkbench {
    pub(super) fn navigate_explorer_branch(&self, key: KeyCode) -> bool {
        if !matches!(key, KeyCode::Left | KeyCode::Right) {
            return false;
        }
        self.with_state(|s| {
            let b = &mut s.project_browser;
            let Some(path) = b.selected.clone() else {
                return;
            };
            let Some(entry) = tree::entry(b, &path) else {
                return;
            };
            let directory = entry.directory;
            let expanded = b.explorer.is_expanded(&path);
            let target = if key == KeyCode::Right {
                if !directory {
                    return;
                }
                if !expanded {
                    // 未装载目录只沿原请求展开；后续按键不能选中loading/more伪行。
                    if b.pages.get(&path).is_some_and(|p| p.entries.is_empty()) {
                        return;
                    }
                    let mut keys = b.explorer.get_expanded_keys();
                    keys.push(path.clone());
                    b.explorer.set_expanded_keys(keys);
                    if !b.pages.contains_key(&path) && !b.loading.contains(&path) {
                        s.host_commands.push(b.request(&path, 0));
                    }
                    return;
                }
                b.pages
                    .get(&path)
                    .and_then(|page| page.entries.first())
                    .map(|entry| entry.path.clone())
            } else if directory && expanded {
                let keys = b.explorer.get_expanded_keys();
                b.explorer
                    .set_expanded_keys(keys.into_iter().filter(|p| p != &path));
                return;
            } else {
                path.rsplit_once('/')
                    .map(|(parent, _)| parent)
                    .filter(|parent| tree::entry(b, parent).is_some_and(|entry| entry.directory))
                    .map(str::to_owned)
            };
            if let Some(target) = target {
                b.selected = Some(target.clone());
                b.explorer.set_selected_keys([target.clone()]);
                b.explorer.reveal_key(&target);
            }
        });
        true
    }
}
