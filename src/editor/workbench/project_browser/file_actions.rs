//! 文件管理的视图命令、命名弹窗和快捷键；实际文件I/O只交给统一Operation。
use super::*;
use crate::core::EventCtx;
mod prompt;

/// 仅消费原宿主回收记录的可用性投影；缺事实时不能自行声称可恢复。
pub(super) fn restore_available(state: &state::EditorWorkbenchState) -> bool {
    state
        .menu_item_states()
        .any(|item| item.command == "project/restore" && !item.disabled)
}

/// 宿主提供当前项目资格，文件类型与目录判断复用原树和原生登记。
pub(super) fn set_main_scene_available(state: &state::EditorWorkbenchState, path: &str) -> bool {
    state
        .menu_item_states()
        .any(|item| item.command == "project/set_main_scene" && !item.disabled)
        && tree::entry(&state.project_browser, path).is_some_and(|entry| {
            !entry.directory
                && xor_document::kind_for_path(std::path::Path::new(&entry.path))
                    == Some(xor_document::NativeKind::Scene)
        })
}
impl EditorWorkbench {
    pub(in crate::editor::workbench) fn apply_project_file_ui(
        &mut self,
        ctx: &mut EventCtx,
        key: &str,
    ) -> bool {
        if !self.read_state(|s| s.project_browser.enabled) {
            return false;
        }
        let target = self.read_state(edit_target::FileActionTarget::current);
        self.apply_project_file_target(ctx, key, target)
    }
    pub(in crate::editor::workbench) fn apply_project_file_target(
        &mut self,
        ctx: &mut EventCtx,
        key: &str,
        target: edit_target::FileActionTarget,
    ) -> bool {
        let edit_target::FileActionTarget {
            selected,
            directory,
            clipboard,
            scope,
        } = target;
        if matches!(
            key,
            "project/new_file" | "project/new_markdown" | "project/new_folder" | "project/rename"
        ) || key.starts_with("project/new_text/")
            || key.starts_with("project/new_native/")
        {
            self.begin_project_inline(ctx, key, selected, directory, scope);
            return true;
        }
        let (title, initial, subject) = match key {
            "project/open" | "project/open_text" | "project/set_main_scene" => {
                if let Some(path) = selected {
                    let command = match key {
                        "project/open" => "project/open_entry",
                        "project/set_main_scene"
                            if !self.read_state(|state| set_main_scene_available(state, &path)) =>
                        {
                            return true;
                        }
                        _ => key,
                    };
                    self.queue_host_command(
                        EditorWorkbenchCommand::new(command)
                            .with_payload(serde_json::json!({"path":path}).to_string())
                            .with_workspace_scope(scope.clone()),
                    );
                }
                return true;
            }
            "project/copy" | "project/cut" => {
                self.with_state(|s| {
                    s.project_browser.clipboard = selected.map(|p| (p, key == "project/cut"))
                });
                return true;
            }
            "project/paste" => {
                let Some((source, cut)) = clipboard else {
                    return true;
                };
                let mut name = source.rsplit('/').next().unwrap_or(&source).to_owned();
                let exists = |name: &str| {
                    self.read_state(|s| {
                        s.project_browser
                            .pages
                            .get(&directory)
                            .is_some_and(|p| p.entries.iter().any(|e| e.name == name))
                    })
                };
                if exists(&name) {
                    let directory = self.read_state(|s| {
                        tree::entry(&s.project_browser, &source)
                            .is_some_and(|entry| entry.directory)
                    });
                    let mut index = 1;
                    loop {
                        let candidate = naming::copy_name(&name, directory, index);
                        if !exists(&candidate) {
                            name = candidate;
                            break;
                        }
                        index += 1;
                    }
                }
                // 原Prompt只保存本次意图；确认不重读之后已变化的文件剪贴板。
                let subject = serde_json::json!({
                    "source":source,"cut":cut,"directory":directory,"scope":scope
                })
                .to_string();
                ("粘贴到当前目录（可修改文件名）", name, subject)
            }
            "project/delete" => {
                if let Some(path) = selected {
                    self.queue_file_request(
                        serde_json::json!({"action":"delete","path":path}),
                        scope.clone(),
                    );
                }
                return true;
            }
            "project/restore" => {
                // 旧菜单与快捷键都重新准入，不把失效文件动作降级成领域Undo。
                if self.read_state(restore_available) {
                    self.queue_host_command(
                        EditorWorkbenchCommand::new(key).with_workspace_scope(scope.clone()),
                    );
                }
                return true;
            }
            "project/refresh" => {
                self.queue_host_command(
                    EditorWorkbenchCommand::new("project/directory")
                        .with_payload(serde_json::json!({"path":directory}).to_string()),
                );
                return true;
            }
            _ => return false,
        };
        self.prompt_dialog.open(ctx, title, key, subject, initial);
        true
    }
    pub(in crate::editor::workbench) fn queue_file_request(
        &self,
        request: serde_json::Value,
        scope: Option<String>,
    ) {
        self.queue_host_command(
            EditorWorkbenchCommand::new("project/files")
                .with_payload(request.to_string())
                .with_workspace_scope(scope),
        );
    }
    pub fn project_drop_directory(&self) -> String {
        self.read_state(|s| {
            let b = &s.project_browser;
            b.selected
                .as_ref()
                .and_then(|p| tree::entry(b, p))
                .filter(|e| e.directory)
                .map(|e| e.path.clone())
                .unwrap_or_else(|| b.current.clone())
        })
    }
}
