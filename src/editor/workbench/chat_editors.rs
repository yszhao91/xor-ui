//! 中央Chat编辑器只保存独立视图状态；消息与执行归原宿主AI会话。
use super::*;
use state::ai::{AiComposerViewState, AiTranscriptViewState};
mod commands;
mod menu;
#[cfg(test)]
mod move_tests;
mod position;
mod scope;
#[cfg(test)]
mod text_edit_tests;
#[derive(Debug, Clone)]
pub(super) struct ChatEditorView {
    pub input: crate::Input,
    pub model: EditorAiModel,
    pub transcript: AiTranscriptViewState,
    pub composer: AiComposerViewState,
}
impl ChatEditorView {
    fn new(model: EditorAiModel) -> Self {
        Self {
            input: crate::Input::new(crate::InputConfig::new()),
            model,
            transcript: Default::default(),
            composer: Default::default(),
        }
    }
    pub(super) fn swap(&mut self, state: &mut state::EditorWorkbenchState) {
        std::mem::swap(&mut self.input, &mut state.ai_input);
        std::mem::swap(&mut self.model, &mut state.ai_model);
        std::mem::swap(&mut self.transcript, &mut state.ai_transcript);
        std::mem::swap(&mut self.composer, &mut state.ai_composer);
    }
}
impl state::EditorWorkbenchState {
    pub(super) fn with_chat_editor<R>(
        &mut self,
        id: &str,
        run: impl FnOnce(&mut Self) -> R,
    ) -> Option<R> {
        let mut view = self.chat_editors.remove(id)?;
        view.swap(self);
        let previous = self.routed_chat_editor.replace(id.into());
        let result = run(self);
        self.routed_chat_editor = previous;
        view.swap(self);
        self.chat_editors.insert(id.into(), view);
        Some(result)
    }
}
impl EditorWorkbench {
    /// 原文件作者资格谓词；布局层不得从文件key创造正文或猜容器。
    pub fn owns_file_view(&self, key: &str) -> bool {
        !self.read_state(|s| {
            key.strip_prefix("text:")
                .is_some_and(|path| !s.text_documents.contains_key(path))
                || key.starts_with("chat:") && !s.chat_editors.contains_key(key)
                || key
                    .strip_prefix("document:")
                    .is_some_and(|id| !s.scene_documents.documents.iter().any(|d| d.id == id))
                || key
                    .strip_prefix("resource:")
                    .is_some_and(|path| !s.resource_documents.contains_key(path))
        })
    }

    /// 新编辑器有独立输入/滚动/消息投影，不把原侧栏Chat移动成同一个页签。
    pub fn open_chat_editor(&mut self, id: &str, model: EditorAiModel) {
        if !self.dock_layout.contains_tab_key(id)
            && matches!(self.context_target.as_ref(),Some(context::WorkbenchContextTarget::Panel(key)) if key==id)
        {
            self.context_menu.set_open(false);
            self.context_target = None;
        }
        self.with_state(|s| {
            s.chat_editors
                .entry(id.into())
                .or_insert_with(|| ChatEditorView::new(model));
        });
        if !self.dock_layout.contains_tab_key(id) {
            self.attach_in_region(
                DockPanelTab::new(id, "新建 Chat").with_icon(crate::SemanticIcon::Assistant.key()),
                workspace::view_regions::ViewRegion::Editor,
            );
        }
        self.dock_layout.activate_tab_by_key(id);
        self.dock_layout.layout();
    }
    /// 只替换该视图的原宿主投影；另一Chat的输入与流状态不受影响。
    pub fn set_chat_editor_model(&self, id: &str, model: EditorAiModel) {
        self.with_state(|s| {
            if let Some(view) = s.chat_editors.get_mut(id) {
                view.model = model;
            }
        });
    }
    /// 布局不能恢复没有Input/会话所有者的空白占位页；历史从原会话库打开。
    pub fn prune_unowned_file_views(&mut self) {
        let stale = self
            .dock_layout
            .all_tabs()
            .into_iter()
            .filter(|tab| !self.owns_file_view(&tab.key))
            .map(|tab| tab.key)
            .collect::<Vec<_>>();
        // 先移除失效正文，再创建默认工作面；否则scene内容别名会命中旧document。
        for key in &stale {
            self.dock_layout.take_tab_by_key(key);
        }
        if self.mode == WorkbenchMode::Main
            && !self.all_panels().iter().any(|tab| tab.key == "scene")
            && stale.iter().any(|key| key.starts_with("document:"))
        {
            self.attach_in_region(
                Self::dock_panel_tab("scene", &t("editor.project.overview"), ""),
                workspace::view_regions::ViewRegion::Editor,
            );
        }
        self.dock_layout.layout();
    }
    /// 标签关闭后宿主保存完成才释放Input与绘制缓存。
    pub fn forget_closed_chat_editor(&self, id: &str) {
        if !self.dock_layout.contains_tab_key(id) {
            self.with_state(|s| {
                s.chat_editors.remove(id);
            });
        }
    }
    pub fn is_chat_editor_open(&self, id: &str) -> bool {
        self.dock_layout.contains_tab_key(id) || self.sidebar_detached_keys.contains(id)
    }
    pub fn chat_editor_drafts(&self) -> Vec<(String, String)> {
        self.read_state(|s| {
            s.chat_editors
                .iter()
                .map(|(id, v)| (id.clone(), v.input.value().to_owned()))
                .collect()
        })
    }
}

#[cfg(test)]
mod tests;
