//! 统一时间线共享Markdown派生缓存、卡片几何和原滚动所有者。
use super::*;
use std::borrow::Cow;
use std::collections::HashSet;
use std::hash::{Hash, Hasher};
#[path = "timeline.rs"]
mod timeline;
#[derive(Clone, Copy)]
pub(super) enum CardKind {
    Turn(usize),
    Message(usize),
    Proposal(usize),
    Tool(usize),
    Arguments(usize),
    Result(usize),
}
pub(super) struct Card {
    pub kind: CardKind,
    pub key: String,
    pub y: f32,
    pub height: f32,
    pub x: f32,
    pub width: f32,
}
fn card_geometry(kind: CardKind, state: &EditorWorkbenchState, available: f32) -> (f32, f32) {
    let (fraction, limit, right) = match kind {
        CardKind::Message(index) => match state.ai_model.messages[index].role {
            EditorAiRole::User => (0.88, 640.0, true),
            EditorAiRole::Assistant => (1.0, 840.0, false),
            EditorAiRole::System => (0.94, 720.0, false),
            EditorAiRole::Tool => (0.94, 760.0, false),
        },
        _ => (1.0, 840.0, false),
    };
    let width = (available * fraction).min(limit).max(0.0);
    (if right { available - width } else { 0.0 }, width)
}
pub(super) fn text_revision(text: &str) -> u64 {
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut hash);
    hash.finish()
}
pub(super) fn body(kind: CardKind, model: &crate::EditorAiModel) -> (Cow<'_, str>, u64, bool) {
    match kind {
        CardKind::Turn(index) => {
            let text = turns::text(model, index, false);
            let revision = text_revision(&text);
            let complete = !turns::messages(model, index)
                .iter()
                .any(|message| message.streaming);
            (Cow::Owned(text), revision, complete)
        }
        CardKind::Message(index) => {
            let message = &model.messages[index];
            (
                Cow::Borrowed(&message.text),
                message.revision,
                !message.streaming,
            )
        }
        CardKind::Result(index) => {
            let message = execution::result(&model.tools[index], &model.messages)
                .expect("卡片只从已有原结果建立");
            (
                Cow::Borrowed(&message.text),
                message.revision,
                !message.streaming,
            )
        }
        CardKind::Arguments(index) => {
            let source = &model.tools[index].arguments;
            (Cow::Borrowed(source), text_revision(source), true)
        }
        CardKind::Proposal(index) => {
            let proposal = &model.proposals[index];
            let text = format!(
                "{}\n{}",
                execution::risk_label(&proposal.risk),
                proposal.summary
            );
            let revision = text_revision(&text);
            (Cow::Owned(text), revision, true)
        }
        CardKind::Tool(index) => {
            let text = execution::summary(&model.tools[index]);
            let revision = text_revision(&text);
            (Cow::Owned(text), revision, true)
        }
    }
}
pub(super) fn prepare(
    ctx: &UIRenderContext,
    bounds: Rect,
    state: &mut EditorWorkbenchState,
) -> Vec<Card> {
    state
        .ai_transcript
        .workbench
        .collapsed_reasoning
        .retain(|id| {
            state.ai_model.messages.iter().any(|message| {
                (message.reasoning && &message.id == id)
                    || (message.role == EditorAiRole::User && format!("turn:{}", message.id) == *id)
            })
        });
    let kinds = timeline::ordered(state);
    let mut cards = Vec::new();
    let mut keys: HashSet<String> = state
        .ai_model
        .messages
        .iter()
        .map(|m| format!("m:{}", m.id))
        .chain(
            state
                .ai_model
                .proposals
                .iter()
                .map(|p| format!("p:{}", p.id)),
        )
        .collect();
    for tool in &state.ai_model.tools {
        keys.insert(format!("t:{}", tool.id));
        keys.insert(format!("a:{}", tool.id));
    }
    let mut y = 0.0;
    for kind in kinds {
        let (x, width) = card_geometry(kind, state, (bounds.width - 12.0).max(0.0));
        let key = match kind {
            CardKind::Turn(i) => turns::key(&state.ai_model, i),
            CardKind::Message(i) => format!("m:{}", state.ai_model.messages[i].id),
            CardKind::Result(i) => format!(
                "m:{}",
                execution::result(&state.ai_model.tools[i], &state.ai_model.messages)
                    .unwrap()
                    .id
            ),
            CardKind::Proposal(i) => format!("p:{}", state.ai_model.proposals[i].id),
            CardKind::Tool(i) => format!("t:{}", state.ai_model.tools[i].id),
            CardKind::Arguments(i) => format!("a:{}", state.ai_model.tools[i].id),
        };
        if let CardKind::Message(index) = kind {
            let message = &state.ai_model.messages[index];
            if message.role == EditorAiRole::Assistant && message.streaming {
                state
                    .ai_transcript
                    .workbench
                    .append_messages
                    .insert(key.clone());
            }
        }
        let body_height = if let CardKind::Turn(index) = kind {
            super::turn_card::prepare(ctx, width, state, index, &mut keys)
        } else if reasoning::is_collapsed(kind, state) {
            0.0
        } else {
            let append_only = state.ai_transcript.workbench.append_messages.contains(&key);
            let (source, revision, complete) = body(kind, &state.ai_model);
            let cache = state
                .ai_transcript
                .cache
                .entry(key.clone())
                .or_insert_with(|| {
                    crate::MarkdownCache::with_style(crate::MarkdownStyle {
                        font_size: 14.0,
                        ..Default::default()
                    })
                });
            if append_only {
                cache
                    .update_append(ctx, &source, revision, (width - 24.0).max(1.0), complete)
                    .height()
            } else {
                cache
                    .update(ctx, &source, revision, (width - 24.0).max(1.0), complete)
                    .height()
            }
        };
        let footer = match kind {
            CardKind::Proposal(i) if !state.ai_model.proposals[i].approved => 30.0,
            _ => 0.0,
        };
        let height = if matches!(kind, CardKind::Turn(_)) {
            body_height
        } else {
            40.0 + body_height + footer
        };
        cards.push(Card {
            kind,
            key,
            y,
            height,
            x,
            width,
        });
        y += height + 10.0;
    }
    // 缓存仅派生原消息；折叠不删除原文，会话切换由header原所有者清空。
    state
        .ai_transcript
        .cache
        .retain(|key, _| keys.contains(key));
    let previous_max = state.ai_transcript.max_offset;
    state.ai_transcript.max_offset = (y - bounds.height).max(0.0);
    if let Some(top) = state.ai_transcript.workbench.restore_top.take() {
        state.ai_transcript.offset_from_bottom = state.ai_transcript.max_offset - top;
    } else if state.ai_transcript.offset_from_bottom > 1.0 {
        state.ai_transcript.offset_from_bottom += state.ai_transcript.max_offset - previous_max;
    }
    state.ai_transcript.offset_from_bottom = state
        .ai_transcript
        .offset_from_bottom
        .clamp(0.0, state.ai_transcript.max_offset);
    cards
}
#[cfg(test)]
#[path = "layout_tests.rs"]
mod tests;
