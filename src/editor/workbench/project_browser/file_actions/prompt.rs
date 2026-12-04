//! 原命名Prompt只消费发起时的源和工作区，不重读后来剪贴板。
use super::*;
impl EditorWorkbench {
    pub(in crate::editor::workbench) fn finish_project_file_prompt(
        &self,
        key: &str,
        subject: &str,
        name: &str,
    ) {
        let join = |directory: &str, name: &str| {
            if directory.is_empty() {
                name.to_owned()
            } else {
                format!("{directory}/{name}")
            }
        };
        let mut scope = None;
        let request = match key {
            "project/new_file" | "project/new_markdown" => {
                serde_json::json!({"action":"write_text","path":join(subject,name),"content":"","create_new":true})
            }
            "project/new_folder" => {
                serde_json::json!({"action":"create_directory","path":join(subject,name)})
            }
            "project/rename" => {
                serde_json::json!({"action":"move","path":subject,"destination":join(subject.rsplit_once('/').map_or("",|(p,_)|p),name)})
            }
            "project/paste" => {
                #[derive(serde::Deserialize)]
                #[serde(deny_unknown_fields)]
                struct PasteTarget {
                    source: String,
                    cut: bool,
                    directory: String,
                    #[serde(default)]
                    scope: Option<String>,
                }
                let Ok(target) = serde_json::from_str::<PasteTarget>(subject) else {
                    self.publish_project_directory_error("", t("editor.project.paste_stale"));
                    return;
                };
                scope = target.scope;
                if self.read_state(|state| state.workspace_session_id.clone()) != scope {
                    self.publish_project_directory_error(
                        "",
                        "原粘贴来源工作区已改变，请重新粘贴".into(),
                    );
                    return;
                }
                serde_json::json!({"action":if target.cut{"move"}else{"copy"},"path":target.source,"destination":join(&target.directory,name)})
            }
            _ => return,
        };
        self.queue_file_request(request, scope);
    }
}
