//! 仅验收真实UI像素，不发模型请求、不执行场景操作，也不声称实际业务已完成。
use super::{UIRenderContext, draw};
use crate::core::component::Component;
use crate::{
    EditorAiMessage, EditorAiModel, EditorAiRole, EditorAiToolActivity, EditorAiToolState,
};
use std::sync::Arc;

fn fixture(workbench: &crate::EditorWorkbench) {
    let mut first = EditorAiMessage::new(
        "first",
        EditorAiRole::Assistant,
        "我会读取当前对象，再一次修改完整的缩放向量。",
    );
    first.tool_call_ids = vec!["inspect".into(), "scale".into()];
    let mut thinking = EditorAiMessage::new(
        "thinking",
        EditorAiRole::Assistant,
        "这是用于界面排版的公开思考夹具，实际模型内容不由UI生成。",
    );
    thinking.reasoning = true;
    workbench.set_ai_model(EditorAiModel {
        conversation_id: "visual-contract".into(), conversation_title: "场景编辑 · 界面验收".into(),
        active_agent_title: "通用助手".into(), model_label: "UI 视觉夹具".into(),
        messages: vec![
            EditorAiMessage::new("question", EditorAiRole::User, "让 Cube 整体放大两倍，保留当前位置。"), thinking, first,
            EditorAiMessage::new("inspect-result", EditorAiRole::Tool, "{\"scale\":[1,1,1]}"),
            EditorAiMessage::new("scale-result", EditorAiRole::Tool, "{\"scale\":[2,2,2]}"),
            EditorAiMessage::new("answer", EditorAiRole::Assistant, "### 操作结果\n\n这是**界面验收夹具**，用于检查多轮输出在同一个回复内排版。\n\n- 完整回答可一次复制\n- 正文支持跨段拖选\n- 工具技术详情默认收起\n\n```text\n缩放：X 2 · Y 2 · Z 2\n```"),
        ],
        tools: vec![
            EditorAiToolActivity { id: "inspect".into(), title: "读取对象属性".into(), status: EditorAiToolState::Succeeded, arguments: "{\"entity_id\":\"Cube\"}".into(), result_message_id: Some("inspect-result".into()), before_revision: Some(78), after_revision: Some(78), ..Default::default() },
            EditorAiToolActivity { id: "scale".into(), title: "修改整体缩放".into(), status: EditorAiToolState::Succeeded, arguments: "{\"scale\":[2,2,2]}".into(), result_message_id: Some("scale-result".into()), before_revision: Some(78), after_revision: Some(79), ..Default::default() },
        ], ..Default::default()
    });
}

#[test]
#[ignore = "实际GPU UI像素：设置XOR_AI_TURN_UI_CAPTURE_DIR后显式运行"]
fn ai_turn_visual_capture() {
    let output = std::path::PathBuf::from(
        std::env::var("XOR_AI_TURN_UI_CAPTURE_DIR").expect("请指定UI证据输出目录"),
    );
    std::fs::create_dir_all(&output).unwrap();
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::DX12,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter =
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .unwrap();
    let (device, queue) =
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).unwrap();
    let (device, queue) = (Arc::new(device), Arc::new(queue));
    std::fs::write(output.join("manifest.json"), serde_json::to_vec_pretty(&serde_json::json!({"scope":"FIXTURE_UI_ONLY_NO_MODEL_NETWORK_OR_DOMAIN_OPERATIONS","adapter":format!("{:?}",adapter.get_info()),"shader":"crates/xor-ui/src/shaders/ui.wgsl"})).unwrap()).unwrap();
    for (name, theme, width, height) in [
        ("light", crate::editor_light_theme(), 1280, 920),
        ("dark", crate::editor_dark_theme(), 1280, 920),
        ("compact", crate::editor_light_theme(), 800, 600),
    ] {
        crate::set_theme(theme.clone());
        let mut profile = crate::EditorWorkbenchProfile::default();
        profile.layout.scene_ratio = 0.27;
        let mut workbench =
            crate::EditorWorkbench::new_with_profile(width as f32, height as f32, profile);
        workbench.update_transform(&crate::Transform2D::identity());
        workbench.layout();
        workbench.activate_panel_tab("ai_assistant");
        fixture(&workbench);
        let mut ctx = UIRenderContext::new(
            width,
            height,
            theme,
            Arc::clone(&device),
            Arc::clone(&queue),
        )
        .unwrap();
        Component::render(&mut workbench, &mut ctx);
        image::save_buffer(
            output.join(format!("ai-turn-{name}.png")),
            &draw::capture(&device, &queue, &ctx),
            width,
            height,
            image::ColorType::Rgba8,
        )
        .unwrap();
    }
    crate::reset_theme();
}
