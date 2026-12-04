//! 原窗口移动前的作者静默资格；不排空队列、不复制正文或历史。
use super::*;
impl EditorWorkbench {
    /// 当前已发布宿主必须持有相同Tab实例；隐藏候选不能提前参与嵌入作者。
    pub fn owns_published_text_tab(&self, tab: &DockPanelTab) -> bool {
        self.host_published
            && self
                .all_panels()
                .iter()
                .any(|current| current.key == tab.key && current.instance_id() == tab.instance_id())
    }
    /// 转移源正文的原Input及编辑队列均已静默；等待不消费另一个窗口的意图。
    pub fn embedded_text_transfer_idle(&self, path: &str, identity: ComponentId) -> bool {
        self.read_state(|state| {
            state.text_documents.get(path).is_some_and(|document| {
                document.input.id() == identity
                    && !document.composing
                    && !document.input.has_ime_preedit()
                    && document.embedded_edits.is_empty()
                    && !document.embedded_pending_history
            })
        })
    }
    /// 已发布本窗Tab的一次性意图；本窗隐藏标签丢弃，外窗/候选保持。
    pub fn take_embedded_text_edits(&self) -> Vec<EmbeddedTextEdit> {
        self.drain_owned_embedded_text_edits(None)
    }
    /// 资源宿主只消费相同Input的原表面；转移中的资源不在列表，原队列保持。
    pub fn take_embedded_text_edits_for_surfaces(
        &self,
        surfaces: &[(String, ComponentId)],
    ) -> Vec<EmbeddedTextEdit> {
        self.drain_owned_embedded_text_edits(Some(surfaces))
    }
    fn drain_owned_embedded_text_edits(
        &self,
        surfaces: Option<&[(String, ComponentId)]>,
    ) -> Vec<EmbeddedTextEdit> {
        if !self.host_published {
            return Vec::new();
        }
        let owned = self
            .all_panels()
            .into_iter()
            .map(|tab| tab.key)
            .collect::<std::collections::HashSet<_>>();
        let visible = self.visible_panel_keys();
        self.with_state(|s| {
            s.text_documents
                .iter_mut()
                .filter(|(path, d)| {
                    owned.contains(&panel_key(path))
                        && surfaces.is_none_or(|items| {
                            items
                                .iter()
                                .any(|(candidate, id)| candidate == *path && *id == d.input.id())
                        })
                })
                .flat_map(|(path, d)| {
                    let edits = std::mem::take(&mut d.embedded_edits);
                    let valid = d.embedded && !d.composing && visible.contains(&panel_key(path));
                    let token = d
                        .embedded_selection
                        .as_ref()
                        .filter(|s| s.revision == d.revision)
                        .map(|s| s.token);
                    if edits.iter().any(|edit| {
                        matches!(edit.command, "undo" | "redo")
                            && (!valid || token != Some(edit.selection))
                    }) {
                        d.embedded_pending_history = false;
                    }
                    edits
                        .into_iter()
                        .filter(move |edit| valid && token == Some(edit.selection))
                        .map(|mut edit| {
                            edit.path = path.clone();
                            edit
                        })
                        .collect::<Vec<_>>()
                })
                .collect()
        })
    }
}
