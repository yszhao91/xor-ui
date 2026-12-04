//! 原工作台跨视图的一次语义按压回执；不复制候选目录、焦点或历史。
use super::super::EditorWorkbenchState;
use crate::ComponentId;
use crate::editor::workbench::state::view_interaction::ViewSource;
use crate::editor::workbench::{EditorAiSuggestion, EditorAiSuggestionKind};

#[derive(Debug, Clone, Default)]
pub(in crate::editor::workbench) enum AiCompletionPress {
    #[default]
    Idle,
    Held(Box<AiCompletionReceipt>),
    Cancelled(ComponentId),
}

#[derive(Debug, Clone)]
pub(in crate::editor::workbench) struct AiCompletionReceipt {
    source: ViewSource,
    input: ComponentId,
    generation: u64,
    trigger: (usize, usize, String),
    workspace_session: Option<String>,
    conversation: String,
    reference_scope: String,
    index: usize,
    candidate: EditorAiSuggestion,
}

fn reference_scope(state: &EditorWorkbenchState, kind: EditorAiSuggestionKind) -> &str {
    match kind {
        EditorAiSuggestionKind::Entity => &state.scene_documents.active_id,
        EditorAiSuggestionKind::Asset => &state.asset_root_path,
        _ => "",
    }
}

impl AiCompletionReceipt {
    fn new(state: &EditorWorkbenchState, source: ViewSource, index: usize) -> Option<Self> {
        if !state.ai_input.focused || state.ai_input.has_ime_preedit() {
            return None;
        }
        let candidate = state.ai_composer.candidates.get(index)?;
        Some(Self {
            source,
            input: state.ai_input.id(),
            generation: state.ai_input.content_generation(),
            trigger: state.ai_composer.trigger.clone()?,
            workspace_session: state.workspace_session_id.clone(),
            conversation: state.ai_model.conversation_id.clone(),
            reference_scope: reference_scope(state, candidate.kind).into(),
            index,
            candidate: candidate.clone(),
        })
    }

    fn matches(&self, state: &EditorWorkbenchState, source: ViewSource, index: usize) -> bool {
        self.source == source
            && self.index == index
            && self.input == state.ai_input.id()
            && self.generation == state.ai_input.content_generation()
            && state.ai_input.focused
            && !state.ai_input.has_ime_preedit()
            && Some(&self.trigger) == state.ai_composer.trigger.as_ref()
            && self.workspace_session == state.workspace_session_id
            && self.conversation == state.ai_model.conversation_id
            && self.reference_scope == reference_scope(state, self.candidate.kind)
            && state.ai_composer.candidates.get(index) == Some(&self.candidate)
    }
}

impl AiCompletionPress {
    /// 重复取消保持尾屏障；只有Click或新鲜Down结束这一旧手势。
    pub(in crate::editor::workbench) fn cancel(&mut self) -> bool {
        if let Self::Held(receipt) = self {
            *self = Self::Cancelled(receipt.source.owner);
            true
        } else {
            false
        }
    }

    /// 缺席/旧宿主不能清理已经迁入其它Owner的新按压。
    pub(in crate::editor::workbench) fn cancel_owned(&mut self, owner: ComponentId) -> bool {
        if matches!(self, Self::Held(receipt) if receipt.source.owner == owner) {
            self.cancel()
        } else {
            false
        }
    }

    /// 直接借原FocusManager的当前值；不另保存焦点，也不撤其它宿主的按压。
    pub(in crate::editor::workbench) fn reconcile_focus(
        &mut self,
        owner: ComponentId,
        focused: Option<ComponentId>,
    ) {
        if matches!(self, Self::Held(receipt) if receipt.source.owner == owner && focused != Some(receipt.input))
        {
            self.cancel();
        }
    }

    pub(in crate::editor::workbench) fn consume_cancelled_click(
        &mut self,
        owner: ComponentId,
    ) -> bool {
        if matches!(self, Self::Cancelled(old_owner) if *old_owner == owner) {
            *self = Self::Idle;
            true
        } else {
            false
        }
    }
}

impl EditorWorkbenchState {
    pub(in crate::editor::workbench) fn begin_completion_press(
        &mut self,
        source: ViewSource,
        index: Option<usize>,
    ) {
        self.ai_completion_press = index
            .and_then(|index| AiCompletionReceipt::new(self, source, index))
            .map(Box::new)
            .map_or(
                AiCompletionPress::Cancelled(source.owner),
                AiCompletionPress::Held,
            );
    }

    /// 只核当前Input所属的回执；另一视图绘制不能取消来源按压，更不能置Idle。
    pub(in crate::editor::workbench) fn reconcile_completion_press(&mut self) {
        if let AiCompletionPress::Held(receipt) = &self.ai_completion_press
            && receipt.input == self.ai_input.id()
            && !receipt.matches(self, receipt.source, receipt.index)
        {
            self.ai_completion_press.cancel();
        }
    }

    pub(in crate::editor::workbench) fn release_completion_press(
        &mut self,
        source: ViewSource,
        index: Option<usize>,
    ) {
        if let AiCompletionPress::Held(receipt) = &self.ai_completion_press
            && receipt.source.owner == source.owner
            && !index.is_some_and(|index| receipt.matches(self, source, index))
        {
            self.ai_completion_press.cancel();
        }
    }

    /// Idle保原Click-only；Held在Click再验，不能把Up当成新的Idle资格。
    pub(in crate::editor::workbench) fn take_completion_click(
        &mut self,
        source: ViewSource,
        index: Option<usize>,
    ) -> bool {
        // 旧宿主的尾事件拒绝且不消费新宿主的回执；不同view永远不能走Idle捷径。
        let owner = match &self.ai_completion_press {
            AiCompletionPress::Idle => None,
            AiCompletionPress::Held(receipt) => Some(receipt.source.owner),
            AiCompletionPress::Cancelled(owner) => Some(*owner),
        };
        if owner.is_some_and(|owner| owner != source.owner) {
            return false;
        }
        match std::mem::take(&mut self.ai_completion_press) {
            AiCompletionPress::Idle => index.is_some(),
            AiCompletionPress::Held(receipt) => {
                index.is_some_and(|index| receipt.matches(self, source, index))
            }
            AiCompletionPress::Cancelled(_) => false,
        }
    }
}
