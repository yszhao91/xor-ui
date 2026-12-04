//! 原事实只投影一次，文字与稳定来源由同一实体/资源/mention目录生成。
use super::*;
use crate::editor::workbench::state::ai::{AiContextFact, AiContextSource};

pub(super) struct ContextFact {
    pub key: &'static str,
    pub label: String,
    pub source: Option<AiContextSource>,
}

pub(super) fn entries(state: &EditorWorkbenchState) -> Vec<ContextFact> {
    let mut entity_mentions = std::collections::HashSet::new();
    let mut asset_mentions = std::collections::HashSet::new();
    for token in state.ai_input.value().split_whitespace() {
        if let Some(id) = token.strip_prefix("@entity:") {
            entity_mentions.insert(id);
        }
        if let Some(id) = token.strip_prefix("@asset:") {
            asset_mentions.insert(id);
        }
    }
    let mentioned_entities: Vec<_> = state
        .entities
        .iter()
        .filter(|e| entity_mentions.contains(e.id.as_str()))
        .collect();
    let mentioned_assets: Vec<_> = state
        .assets
        .iter()
        .filter(|a| asset_mentions.contains(a.id.as_str()))
        .collect();
    let selected = state
        .entities
        .iter()
        .find(|e| e.id == state.selected_entity_id);
    let entity = selected.map_or_else(
        || state.scene_name.clone(),
        |e| {
            if state.selected_entity_ids.len() > 1 {
                format!("{} +{}", e.label, state.selected_entity_ids.len() - 1)
            } else {
                e.label.clone()
            }
        },
    );
    let asset = state
        .selected_asset_id
        .as_ref()
        .and_then(|id| state.assets.iter().find(|a| &a.id == id));
    let entity_label = mentioned_entities.first().map_or_else(
        || format!("{}: {entity}", t("editor.ai_context_scene")),
        |e| format!("@{} · {}", e.label, mentioned_entities.len()),
    );
    let asset_label = mentioned_assets.first().map_or_else(
        || {
            asset.map_or_else(String::new, |a| {
                format!("{}: {}", t("editor.ai_suggestion_asset"), a.name)
            })
        },
        |a| format!("@{} · {}", a.name, mentioned_assets.len()),
    );
    let source = |fact| AiContextSource {
        workspace_session_id: state.workspace_session_id.clone(),
        conversation_id: state.ai_model.conversation_id.clone(),
        fact,
    };
    let project_only = state.project_browser.enabled && !state.project_browser.scene_active;
    let mut entries = Vec::new();
    if project_only {
        entries.push(ContextFact {
            key: "project_context",
            label: state.project_browser.name.clone(),
            // 没有原App会话事实仍可画标签，但不能用None==None授予项目hover。
            source: state
                .workspace_session_id
                .as_ref()
                .map(|_| source(AiContextFact::Project)),
        });
    } else if !mentioned_entities.is_empty()
        || selected.is_some()
        || !state.scene_documents.active_id.is_empty()
    {
        entries.push(ContextFact {
            key: "scene_context",
            label: entity_label,
            source: Some(source(AiContextFact::Scene {
                document_id: state.scene_documents.active_id.clone(),
                primary_entity_id: selected.map(|entity| entity.id.clone()),
                selected_entity_ids: state.selected_entity_ids.clone(),
                mentioned_entity_ids: mentioned_entities
                    .iter()
                    .map(|entity| entity.id.clone())
                    .collect(),
            })),
        });
    }
    if !mentioned_assets.is_empty() || asset.is_some() {
        entries.push(ContextFact {
            key: "asset_context",
            label: asset_label,
            source: Some(source(AiContextFact::Asset {
                catalog_root: state.asset_root_path.clone(),
                selected_asset_id: asset.map(|asset| asset.id.clone()),
                mentioned_asset_ids: mentioned_assets
                    .iter()
                    .map(|asset| asset.id.clone())
                    .collect(),
            })),
        });
    }
    entries
}
