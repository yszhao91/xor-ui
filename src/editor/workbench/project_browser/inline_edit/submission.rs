//! 命名验证与原文件Operation请求组装；实际写入仍由宿主唯一文件服务执行。
use super::*;

impl EditorWorkbench {
    pub(super) fn submit_project_inline(&self, ctx: &mut EventCtx) {
        let cancel = self.with_state(|s| {
            let scope = s.workspace_session_id.clone();
            let browser = &mut s.project_browser;
            let Some(edit) = &mut browser.inline else {
                return false;
            };
            if edit.scope != scope {
                edit.error = Some("原命名来源工作区已改变，请取消后重新操作".into());
                return false;
            }
            let name = edit.input.value();
            if name.trim().is_empty() {
                return true;
            }
            if name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
                || name == "."
                || name == ".."
                || name.ends_with([' ', '.'])
            {
                edit.error = Some(t("editor.project.invalid_name"));
                return false;
            }
            let target = edit.target_path();
            let collision = browser.pages.get(&edit.parent).is_some_and(|page| {
                page.entries.iter().any(|entry| {
                    entry.path.eq_ignore_ascii_case(&target) && entry.path != edit.subject
                })
            });
            if collision {
                edit.error = Some(t("editor.project.name_exists"));
                return false;
            }
            if edit.action == "project/rename" && target == edit.subject {
                return true;
            }
            let request = match edit.action.as_str() {
                "project/rename" => serde_json::json!({
                    "action": "move", "path": edit.subject, "destination": target
                }),
                "project/new_folder" => serde_json::json!({
                    "action": "create_directory", "path": target
                }),
                _ if xor_document::kind_for_path(std::path::Path::new(&target)).is_some() => serde_json::json!({
                    "action":"create_native", "path":target,
                    "kind":xor_document::kind_for_path(std::path::Path::new(&target)).expect("原生文件类型已判定")
                }),
                _ if edit.action.starts_with("project/new_native/") => {
                    edit.error = Some(t("native.invalid_suffix")); return false;
                }
                _ => serde_json::json!({
                    "action": "write_text", "path": target, "content": "", "create_new": true
                }),
            };
            edit.submitted = true;
            edit.error = None;
            s.host_commands.push(
                EditorWorkbenchCommand::new("project/inline_file")
                    .with_payload(request.to_string())
                    .with_workspace_scope(edit.scope.clone()),
            );
            false
        });
        if cancel {
            self.cancel_project_inline(ctx);
        }
        ctx.request_redraw();
    }
}
