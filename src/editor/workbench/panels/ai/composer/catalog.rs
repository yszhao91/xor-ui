//! 词段使用原光标字素索引；候选只来自真实注册目录与原场景/资产投影。
use super::*;
use unicode_segmentation::UnicodeSegmentation;
/// 只移除宿主按实际种类添加的显示前缀；候选正文和插入值保持原样。
fn searchable_description(item: &EditorAiSuggestion) -> &str {
    let prefix = match item.kind {
        EditorAiSuggestionKind::Agent => "Agent · ",
        EditorAiSuggestionKind::Skill => "Skill · ",
        EditorAiSuggestionKind::Tool => "Tool · ",
        _ => return &item.description,
    };
    item.description
        .strip_prefix(prefix)
        .unwrap_or(&item.description)
}
fn trigger(input: &xor_ui::Input) -> Option<(usize, usize, String)> {
    if !input.focused || input.config.disabled || input.ime_state.preedit.is_some() {
        return None;
    }
    let caret = input.caret_grapheme_index();
    let prefix: Vec<_> = input.value().graphemes(true).take(caret).collect();
    let end = input
        .value()
        .graphemes(true)
        .enumerate()
        .skip(caret)
        .find(|(_, g)| g.chars().any(char::is_whitespace))
        .map_or(input.value().graphemes(true).count(), |(i, _)| i);
    let line_start = prefix
        .iter()
        .rposition(|g| g.contains('\n'))
        .map_or(0, |i| i + 1);
    let directive_start = prefix
        .iter()
        .enumerate()
        .skip(line_start)
        .find(|(_, g)| !g.chars().any(char::is_whitespace))
        .map(|(i, _)| i)
        .unwrap_or(caret);
    let directive = prefix[directive_start..].concat();
    let parts: Vec<_> = directive.split_whitespace().collect();
    if parts
        .first()
        .is_some_and(|word| matches!(*word, "/agent" | "/skill" | "/tool"))
        && parts.len() <= 2
        && !(parts.len() == 2 && directive.ends_with(char::is_whitespace))
    {
        return Some((directive_start, end, directive));
    }
    let start = prefix
        .iter()
        .rposition(|g| g.chars().any(char::is_whitespace))
        .map_or(0, |i| i + 1);
    let word = prefix[start..].concat();
    matches!(word.chars().next(), Some('/' | '@')).then_some((start, end, word))
}
pub(in crate::editor::workbench) fn refresh(state: &mut EditorWorkbenchState) {
    let token = trigger(&state.ai_input);
    let revisions = (state.scene_hierarchy_revision, state.asset_catalog_revision);
    if token == state.ai_composer.trigger
        && revisions == state.ai_composer.source_revisions
        && !state.ai_composer.catalog_dirty
    {
        state.reconcile_completion_press();
        return;
    }
    state.ai_composer.trigger = token.clone();
    state.ai_composer.source_revisions = revisions;
    state.ai_composer.catalog_dirty = false;
    state.ai_composer.selected = 0;
    state.ai_composer.scroll_row = 0;
    state.ai_composer.candidates.clear();
    let Some((_, _, word)) = token else {
        state.ai_composer.dismissed = None;
        state.reconcile_completion_press();
        return;
    };
    let raw = word[1..].to_lowercase();
    let directive = raw.split_whitespace().next().unwrap_or("");
    let kind = if word.starts_with('/') {
        match directive {
            "agent" => Some(EditorAiSuggestionKind::Agent),
            "skill" => Some(EditorAiSuggestionKind::Skill),
            "tool" => Some(EditorAiSuggestionKind::Tool),
            _ => None,
        }
    } else if raw.starts_with("entity:") {
        Some(EditorAiSuggestionKind::Entity)
    } else if raw.starts_with("asset:") {
        Some(EditorAiSuggestionKind::Asset)
    } else {
        None
    };
    let query = match kind {
        Some(
            EditorAiSuggestionKind::Agent
            | EditorAiSuggestionKind::Skill
            | EditorAiSuggestionKind::Tool,
        ) => raw
            .strip_prefix(directive)
            .unwrap_or("")
            .trim_start()
            .to_string(),
        Some(EditorAiSuggestionKind::Entity) => raw[7..].to_string(),
        Some(EditorAiSuggestionKind::Asset) => raw[6..].to_string(),
        _ => raw,
    };
    let matches_query = |id: &str, label: &str, description: &str| {
        query.is_empty()
            || id.to_lowercase().contains(&query)
            || label.to_lowercase().contains(&query)
            || description.to_lowercase().contains(&query)
    };
    if word.starts_with('/') {
        state.ai_composer.candidates.extend(
            state
                .ai_model
                .composer_catalog
                .iter()
                .filter(|item| kind.is_none_or(|kind| item.kind == kind))
                .filter(|item| {
                    matches!(
                        item.kind,
                        EditorAiSuggestionKind::Agent
                            | EditorAiSuggestionKind::Skill
                            | EditorAiSuggestionKind::Tool
                    )
                })
                .filter(|item| matches_query(&item.id, &item.label, searchable_description(item)))
                .cloned(),
        );
    } else {
        state.ai_composer.candidates.extend(
            state
                .entities
                .iter()
                .filter(|e| {
                    kind != Some(EditorAiSuggestionKind::Asset)
                        && matches_query(&e.id, &e.label, &e.actor_class_id)
                })
                .map(|e| EditorAiSuggestion {
                    kind: EditorAiSuggestionKind::Entity,
                    id: e.id.clone(),
                    label: e.label.clone(),
                    description: e.actor_class_id.clone(),
                    insert_text: format!("@entity:{}", e.id),
                }),
        );
        state.ai_composer.candidates.extend(
            state
                .assets
                .iter()
                .filter(|a| {
                    kind != Some(EditorAiSuggestionKind::Entity)
                        && matches_query(&a.id, &a.name, &a.path)
                })
                .map(|a| EditorAiSuggestion {
                    kind: EditorAiSuggestionKind::Asset,
                    id: a.id.clone(),
                    label: a.name.clone(),
                    description: a.path.clone(),
                    insert_text: format!("@asset:{}", a.id),
                }),
        );
    }
    state.reconcile_completion_press();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_removes_only_matching_registered_kind_display_prefix() {
        for (kind, prefix) in [
            (EditorAiSuggestionKind::Agent, "Agent · "),
            (EditorAiSuggestionKind::Skill, "Skill · "),
            (EditorAiSuggestionKind::Tool, "Tool · "),
        ] {
            let mut item = EditorAiSuggestion {
                kind,
                id: "real".into(),
                label: "真实项".into(),
                description: format!("{prefix}正文"),
                insert_text: "原始token".into(),
            };
            assert_eq!(searchable_description(&item), "正文");
            assert_eq!(item.description, format!("{prefix}正文"));
            item.description = "Agent正文 · 原作者说明".into();
            assert_eq!(searchable_description(&item), item.description);
        }
    }
    #[test]
    fn current_caret_token_is_replaced_not_the_text_tail() {
        let mut input = xor_ui::Input::with_value("请看 @蓝色 后半段保留");
        input.focused = true;
        input.replace_grapheme_range(6, 6, "").unwrap();
        assert_eq!(trigger(&input), Some((3, 6, "@蓝色".into())));
        input
            .replace_grapheme_range(3, 6, "@entity:real_stable_id ")
            .unwrap();
        assert_eq!(input.value(), "请看 @entity:real_stable_id  后半段保留");
    }
}
