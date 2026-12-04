//! 一次用户请求的只读投影：历史事实保留在宿主，续轮不再拆成多张回答卡。
use crate::{EditorAiMessage, EditorAiModel, EditorAiRole};
use std::collections::HashSet;

pub(in crate::editor::workbench) fn key(model: &EditorAiModel, start: usize) -> String {
    format!("turn:{}", model.messages[start].id)
}
pub(super) fn range(model: &EditorAiModel, start: usize) -> std::ops::Range<usize> {
    let end = model.messages[start + 1..]
        .iter()
        .position(|message| message.role == EditorAiRole::User)
        .map_or(model.messages.len(), |offset| start + 1 + offset);
    start + 1..end
}
pub(super) fn messages(model: &EditorAiModel, start: usize) -> &[EditorAiMessage] {
    &model.messages[range(model, start)]
}
pub(super) fn text(model: &EditorAiModel, start: usize, reasoning: bool) -> String {
    messages(model, start)
        .iter()
        .filter(|message| {
            message.role == EditorAiRole::Assistant
                && message.reasoning == reasoning
                && message.id != "welcome"
                && !message.text.trim().is_empty()
        })
        .map(|message| message.text.as_str())
        .collect::<Vec<_>>()
        .join("\n\n")
}
pub(super) fn tools(model: &EditorAiModel, start: usize) -> Vec<usize> {
    let messages = messages(model, start);
    let mut seen = HashSet::new();
    let mut tools = Vec::new();
    for message in messages {
        for id in &message.tool_call_ids {
            if let Some(index) = model.tools.iter().position(|tool| &tool.id == id)
                && seen.insert(index)
            {
                tools.push(index);
            }
        }
        if message.role == EditorAiRole::Tool
            && let Some(index) = model
                .tools
                .iter()
                .position(|tool| tool.result_message_id.as_deref() == Some(message.id.as_str()))
            && seen.insert(index)
        {
            tools.push(index);
        }
    }
    tools
}
pub(in crate::editor::workbench) fn source(model: &EditorAiModel, id: &str) -> Option<String> {
    if let Some(id) = id.strip_prefix("turn:") {
        let (id, reasoning) = id
            .strip_suffix(":thinking")
            .map_or((id, false), |id| (id, true));
        return model
            .messages
            .iter()
            .position(|message| message.id == id)
            .map(|start| text(model, start, reasoning));
    }
    model
        .messages
        .iter()
        .find(|message| message.id == id)
        .map(|message| message.text.clone())
}

#[cfg(test)]
#[path = "turn_tests.rs"]
mod tests;
