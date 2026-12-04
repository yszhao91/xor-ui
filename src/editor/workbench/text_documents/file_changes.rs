//! 文件回执只移动原作者和原Tab元数据；不重新打开文件或建立另一份历史。
use super::*;
impl EditorWorkbench {
    /// 删除成功后关闭相应的干净缓冲；未保存缓冲在宿主准入时已拒绝删除。
    pub fn remove_text_documents_under(&mut self, path: &str) {
        let paths = self.read_state(|s| {
            s.text_documents
                .keys()
                .filter(|p| *p == path || p.starts_with(&format!("{path}/")))
                .cloned()
                .collect::<Vec<_>>()
        });
        for path in paths {
            if self.unsaved_text_documents().contains(&path) {
                self.publish_text_error(
                    &path,
                    "文件已回收；未保存内容仍保留，请恢复文件后保存".into(),
                );
            } else {
                self.close_text_document(&path);
            }
        }
    }

    fn text_document_remap_plan(
        &self,
        source: &str,
        destination: &str,
    ) -> Result<Vec<crate::core::dock::DockTabMetadataUpdate>, String> {
        let prefix = format!("{source}/");
        let light = crate::current_theme().colors.text_primary[0] < 0.5;
        self.read_state(|state| {
            let mut plan = Vec::new();
            for (path, view) in state
                .text_documents
                .iter()
                .filter(|(p, _)| *p == source || p.starts_with(&prefix))
            {
                let target = format!("{destination}{}", &path[source.len()..]);
                if path != &target && state.text_documents.contains_key(&target) {
                    return Err("改名目标已有打开的文本作者，请先关闭目标文档".to_owned());
                }
                let label = format!(
                    "{}{}",
                    target.rsplit('/').next().unwrap_or(&target),
                    if view.input.config.value != view.saved {
                        " ●"
                    } else {
                        ""
                    }
                );
                let icon = Some(crate::file_icon_key(&target, false, false, light));
                plan.push(crate::core::dock::DockTabMetadataUpdate {
                    source: panel_key(path),
                    target: panel_key(&target),
                    label,
                    icon,
                });
            }
            Ok(plan)
        })
    }
    /// 原入队与回执复用同一作者计划及Dock整批准入；不复制正文或历史。
    pub fn validate_text_document_remap(
        &self,
        source: &str,
        destination: &str,
    ) -> Result<(), String> {
        let plan = self.text_document_remap_plan(source, destination)?;
        self.dock_layout.validate_tab_metadata_updates(&plan)
    }
    /// 文件移动成功后批次更新原作者与Tab；预检失败保留原内容并发布目录错误。
    pub fn remap_text_documents(&mut self, source: &str, destination: &str) {
        let result = (|| {
            let plan = self.text_document_remap_plan(source, destination)?;
            self.dock_layout.apply_tab_metadata_updates(&plan)?;
            self.with_state(|state| {
                for update in plan {
                    let path = update.source.strip_prefix("text:").expect("原文本计划源键");
                    let target = update
                        .target
                        .strip_prefix("text:")
                        .expect("原文本计划目标键");
                    if let Some(mut view) = state.text_documents.remove(path) {
                        view.revision = view.revision.wrapping_add(1);
                        view.embedded_selection = None;
                        state.text_documents.insert(target.into(), view);
                        state.text_status_revision = state.text_status_revision.wrapping_add(1);
                    }
                    if state.active_text_path.as_deref() == Some(path) {
                        state.active_text_path = Some(target.into());
                    }
                }
            });
            Ok::<(), String>(())
        })();
        if let Err(error) = result {
            self.publish_project_directory_error(
                source,
                format!("文件路径已改变，原编辑缓冲仍保留：{error}"),
            );
        }
    }
}
