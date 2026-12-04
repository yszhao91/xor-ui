//! 单一时间线只引用原消息/工具/计划索引，不复制输出或生成虚构执行记录。
use super::*;
use std::collections::{HashMap, HashSet};
pub(super) fn ordered(state: &EditorWorkbenchState) -> Vec<CardKind> {
    if state
        .ai_model
        .messages
        .iter()
        .any(|message| message.role == EditorAiRole::User)
    {
        let model = &state.ai_model;
        let mut cards = Vec::new();
        let mut seen_tools = HashSet::new();
        let mut covered = HashSet::new();
        for (index, message) in model.messages.iter().enumerate() {
            if covered.contains(&index) {
                continue;
            }
            if message.role == EditorAiRole::User {
                cards.push(CardKind::Message(index));
                let range = turns::range(model, index);
                if !range.is_empty() {
                    cards.push(CardKind::Turn(index));
                    covered.extend(range.filter(|index| {
                        let message = &model.messages[*index];
                        message.role == EditorAiRole::Assistant
                            || (message.role == EditorAiRole::Tool
                                && model.tools.iter().any(|tool| {
                                    tool.result_message_id.as_deref() == Some(message.id.as_str())
                                }))
                    }));
                    seen_tools.extend(turns::tools(model, index));
                    for (proposal_index, proposal) in model
                        .proposals
                        .iter()
                        .enumerate()
                        .filter(|(_, proposal)| !proposal.approved)
                    {
                        if proposal.tool_call_id.as_deref().is_some_and(|id| {
                            turns::tools(model, index)
                                .iter()
                                .any(|tool| model.tools[*tool].id == id)
                        }) {
                            cards.push(CardKind::Proposal(proposal_index));
                        }
                    }
                }
            } else if message.id != "welcome" && !message.text.trim().is_empty() {
                cards.push(CardKind::Message(index));
            }
        }
        // 无锚点的旧工具仍保留，不能静默丢失历史。
        for (index, _) in model
            .tools
            .iter()
            .enumerate()
            .filter(|(index, _)| !seen_tools.contains(index))
        {
            cards.push(CardKind::Tool(index));
            if state
                .ai_transcript
                .workbench
                .expanded_tools
                .contains(&model.tools[index].id)
            {
                if !model.tools[index].arguments.is_empty() {
                    cards.push(CardKind::Arguments(index));
                }
                if execution::result(&model.tools[index], &model.messages).is_some() {
                    cards.push(CardKind::Result(index));
                }
            }
        }
        for (index, proposal) in model
            .proposals
            .iter()
            .enumerate()
            .filter(|(_, proposal)| !proposal.approved)
        {
            if proposal.tool_call_id.as_deref().is_none_or(|id| {
                !model
                    .tools
                    .iter()
                    .enumerate()
                    .any(|(index, tool)| seen_tools.contains(&index) && tool.id == id)
            }) {
                cards.push(CardKind::Proposal(index));
            }
        }
        return cards;
    }
    legacy_ordered(state)
}
fn legacy_ordered(state: &EditorWorkbenchState) -> Vec<CardKind> {
    let model = &state.ai_model;
    let tools = model
        .tools
        .iter()
        .enumerate()
        .map(|(i, tool)| (tool.id.as_str(), i))
        .collect();
    let results = model
        .tools
        .iter()
        .enumerate()
        .filter_map(|(i, tool)| tool.result_message_id.as_deref().map(|id| (id, i)))
        .collect::<HashMap<_, _>>();
    let approvals = model
        .proposals
        .iter()
        .enumerate()
        .filter(|(_, proposal)| !proposal.approved)
        .filter_map(|(i, proposal)| proposal.tool_call_id.as_deref().map(|id| (id, i)))
        .collect();
    let anchored = model
        .messages
        .iter()
        .flat_map(|message| message.tool_call_ids.iter().map(String::as_str))
        .collect::<HashSet<_>>();
    let mut timeline = Timeline {
        model,
        expanded: &state.ai_transcript.workbench.expanded_tools,
        tools,
        approvals,
        seen_tools: HashSet::new(),
        seen_proposals: HashSet::new(),
        cards: Vec::new(),
    };
    for (index, message) in model.messages.iter().enumerate() {
        if message.role == EditorAiRole::Tool {
            if let Some(tool) = results.get(message.id.as_str()) {
                if !anchored.contains(model.tools[*tool].id.as_str()) {
                    timeline.call(model.tools[*tool].id.as_str());
                }
            } else {
                timeline.cards.push(CardKind::Message(index));
            }
        } else if message.id != "welcome" && !message.text.trim().is_empty() {
            timeline.cards.push(CardKind::Message(index));
        }
        // Assistant的空正文仍可作为真实工具回合锚点，但不额外绘制空白回答卡。
        for id in &message.tool_call_ids {
            timeline.call(id);
        }
    }
    // 旧历史无可定位锚点时仍保全可读工具与计划，绝不删除原记录。
    for tool in &model.tools {
        timeline.call(&tool.id);
    }
    for (index, proposal) in model.proposals.iter().enumerate() {
        if timeline.seen_proposals.contains(&index) {
            continue;
        }
        if !proposal.approved {
            if let Some(id) = proposal.tool_call_id.as_deref() {
                timeline.call(id);
            } else {
                timeline.cards.push(CardKind::Proposal(index));
            }
        } else if proposal
            .tool_call_id
            .as_deref()
            .is_none_or(|id| !timeline.tools.contains_key(id))
        {
            timeline.cards.push(CardKind::Proposal(index));
        }
    }
    timeline.cards
}
struct Timeline<'a> {
    model: &'a crate::EditorAiModel,
    expanded: &'a HashSet<String>,
    tools: HashMap<&'a str, usize>,
    approvals: HashMap<&'a str, usize>,
    seen_tools: HashSet<&'a str>,
    seen_proposals: HashSet<usize>,
    cards: Vec<CardKind>,
}
impl<'a> Timeline<'a> {
    fn call(&mut self, id: &'a str) {
        if !self.seen_tools.insert(id) {
            return;
        }
        if let Some(index) = self.approvals.get(id).copied() {
            self.cards.push(CardKind::Proposal(index));
            self.seen_proposals.insert(index);
        } else if let Some(index) = self.tools.get(id).copied() {
            self.cards.push(CardKind::Tool(index));
        }
        if let Some(index) = self.tools.get(id).copied() {
            let tool = &self.model.tools[index];
            if self.expanded.contains(id) {
                if !tool.arguments.is_empty() {
                    self.cards.push(CardKind::Arguments(index));
                }
                if execution::result(tool, &self.model.messages).is_some() {
                    self.cards.push(CardKind::Result(index));
                }
            }
        }
    }
}
