//! 实际控件配置验收会话数量、标题与说明，窄宽布局共用命中范围。
use super::*;
use crate::editor::workbench::{EditorAiConversationSummary, EditorAiModel, EditorWorkbench};

#[test]
fn actual_history_count_and_option_description_preserve_original_title() {
    let workbench = EditorWorkbench::new(1200.0, 760.0);
    for count in [0, 1, 8] {
        workbench.set_ai_model(EditorAiModel {
            conversation_id: "s0".into(),
            conversation_title: "当前遗迹工作".into(),
            messages: vec![],
            conversations: (0..count)
                .map(|index| EditorAiConversationSummary {
                    id: format!("s{index}"),
                    title: format!("遗迹{index}"),
                    message_count: 7,
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        });
        workbench.with_state(|state| {
            configure(
                state,
                Rect::new(0.0, 0.0, 1250.0, 400.0),
                Transform2D::identity(),
            );
            assert_eq!(
                status::count_label(state),
                format!("{} {count}", t("editor.ai_history_label"))
            );
            let select = &state.ai_transcript.workbench.session_select;
            assert_eq!(select.config.options.len(), count);
            if count > 0 {
                assert_eq!(select.config.options[0].label, "遗迹0");
                assert_eq!(
                    select.config.options[0].description,
                    Some(status::message_count(7))
                );
                assert!(status::metadata(state).contains(&status::message_count(7)));
            } else {
                assert!(select.config.disabled);
                assert_eq!(status::metadata(state), t("editor.ai_current_unsent"));
            }
        });
    }
}

#[test]
fn session_actions_remain_adjacent_and_inside_narrow_and_wide_panels() {
    for width in [320.0, 442.0, 520.0, 1250.0, 1920.0] {
        let panel = Rect::new(20.0, 10.0, width, 272.0);
        let count = geometry::header_inner(panel);
        let title = geometry::session_rect(panel);
        let new = geometry::new_session_rect(panel);
        let settings = geometry::settings_rect(panel);
        assert!(title.x == count.x && title.width > 100.0);
        assert!(new.x - title.right() <= 8.01);
        assert!(settings.x - new.right() <= 8.01);
        assert!(settings.right() <= panel.right());
        assert!(geometry::more_rect(panel).right() <= panel.right());
        let agent = geometry::agent_rect(panel);
        assert!(agent.right() < settings.right());
        assert!(geometry::composer_rect(panel).contains(crate::Point::new(agent.x, agent.y)));
        assert!(geometry::transcript_rect(panel).bottom() <= geometry::input_rect(panel).y);
    }
}
