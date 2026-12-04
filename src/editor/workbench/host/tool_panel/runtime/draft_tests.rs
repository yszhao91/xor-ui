use super::*;
use crate::editor::workbench::host::*;
#[test]
fn fact_refresh_preserves_same_input_ime_and_other_plugin_requests() {
    let mut w = EditorWorkbench::new(1200.0, 800.0);
    w.register_tool_panel_deferred(
        EditorPanelDescriptor {
            id: "scm".into(),
            label: "SCM".into(),
            category: "project".into(),
            allow_close: true,
            allow_detach: false,
        },
        "scene",
        DockDirection::Left,
    );
    let mut model = EditorToolPanelModel::new("scm", "SCM");
    let mut section = EditorToolSection::new("commit", "Commit");
    section.items.push(EditorToolPanelItem::Field(
        EditorToolField::new(
            "message",
            "Message",
            EditorToolFieldKind::Text(EditorToolTextField::default()),
        )
        .with_value(EditorToolValue::Text("draft".into())),
    ));
    model.sections.push(section);
    w.set_tool_panel_model(model.clone());
    let id = w.read_state(|s| s.tool_panel_sessions["scm"].inputs[&"message".into()].id());
    w.with_state(|s| {
        let input = s
            .tool_panel_sessions
            .get_mut("scm")
            .unwrap()
            .inputs
            .get_mut(&"message".into())
            .unwrap();
        input.set_value("中文草稿");
        input.ime_state.preedit = Some("pin".into());
    });
    model.revision = 2;
    w.set_tool_panel_model_preserving_drafts(model);
    w.read_state(|s| {
        let input = &s.tool_panel_sessions["scm"].inputs[&"message".into()];
        assert_eq!(input.id(), id);
        assert_eq!(input.value(), "中文草稿");
        assert!(input.has_ime_preedit());
    });
    w.with_state(|s| {
        for panel in ["cad", "scm"] {
            s.tool_panel_requests
                .push(EditorToolPanelRequest::ValueChanged(
                    EditorToolValueChangeRequest {
                        panel_id: panel.into(),
                        value_id: "message".into(),
                        revision: 2,
                        value: None,
                    },
                ));
        }
    });
    assert_eq!(w.take_tool_panel_requests_for(&["scm"]).len(), 1);
    assert_eq!(w.take_tool_panel_requests_for(&["cad"]).len(), 1);
}
