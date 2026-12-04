//! 原模型克隆/发布共享万项目录，JSON数组及缺省值仍保持旧合同。
use super::*;
use crate::editor::workbench::{EditorAiModel, EditorAiSuggestionKind, EditorWorkbench};

fn suggestions(count: usize) -> Arc<[EditorAiSuggestion]> {
    (0..count)
        .map(|index| EditorAiSuggestion {
            kind: EditorAiSuggestionKind::Tool,
            id: format!("plugin.sample{index}"),
            label: format!("真实建议{index}"),
            description: "真实注册说明".into(),
            insert_text: format!("/tool plugin.sample{index} {{}}"),
        })
        .collect()
}

#[test]
fn ten_thousand_suggestions_model_clone_and_status_publish_keep_same_allocation() {
    let catalog = suggestions(10_000);
    let model = EditorAiModel {
        composer_catalog: Arc::clone(&catalog),
        ..Default::default()
    };
    let workbench = EditorWorkbench::new(1200.0, 760.0);
    workbench.set_ai_model(model.clone());
    workbench.with_state(|state| state.ai_composer.catalog_dirty = false);
    for index in 0..8 {
        let mut frame = model.clone();
        assert!(Arc::ptr_eq(&catalog, &frame.composer_catalog));
        frame.status = format!("实际状态{index}");
        assert!(workbench.set_ai_model(frame));
        workbench.read_state(|state| {
            assert!(Arc::ptr_eq(&catalog, &state.ai_model.composer_catalog));
            assert!(!state.ai_composer.catalog_dirty, "状态发布不能重建输入补全");
        });
    }
}

#[test]
fn shared_suggestions_preserve_json_array_round_trip_and_missing_field_default() {
    let model = EditorAiModel {
        composer_catalog: suggestions(2),
        ..Default::default()
    };
    let mut json = serde_json::to_value(&model).unwrap();
    assert!(json["composer_catalog"].is_array());
    let decoded: EditorAiModel = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(decoded, model);
    json.as_object_mut().unwrap().remove("composer_catalog");
    let legacy: EditorAiModel = serde_json::from_value(json).unwrap();
    assert!(legacy.composer_catalog.is_empty());
}
