//! 实际工作台/设置组件的GPU像素；夹具目录与对话不代表原生领域验收。
use super::{UIRenderContext, draw};
use crate::{
    Component, DockLayout, EditorSettingsWindow, EditorWorkbench, EditorWorkbenchProfile, Point,
    Rect, Transform2D, UiEvent, UiRuntime,
};
use std::{path::Path, sync::Arc};
fn root(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn panel(view: &EditorWorkbench, key: &str, width: f32, height: f32) -> Rect {
    // 同一真实Dock树；也允许查询组内未激活的功能Tab。
    let mut dock = DockLayout::new(Rect::new(48., 35., width - 48., height - 57.));
    dock.root = view.dock_layout_snapshot();
    dock.layout();
    let id = dock
        .panel_for_tab(key)
        .unwrap_or_else(|| panic!("实际面板缺席：{key}"));
    dock.panel_rect(&id).expect("真实树布局应有面板几何")
}
fn click(runtime: &mut UiRuntime, point: Point) {
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
}
fn save(
    output: &str,
    name: &str,
    ctx: &UIRenderContext,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
) {
    image::save_buffer(
        Path::new(output).join(name),
        &draw::capture(device, queue, ctx),
        ctx.width,
        ctx.height,
        image::ColorType::Rgba8,
    )
    .unwrap();
}
pub(super) fn capture(
    output: &str,
    profile: EditorWorkbenchProfile,
    device: &Arc<wgpu::Device>,
    queue: &Arc<wgpu::Queue>,
) {
    assert!(profile.compact_shell, "先导出当前真实产品的紧凑工作台配置");
    let model: crate::EditorSettingsModel = serde_json::from_slice(
        &std::fs::read(Path::new(output).join("settings-model.json")).unwrap(),
    )
    .unwrap();
    for (name, theme, scale) in [
        ("light", crate::editor_light_theme(), 1.0),
        ("dark", crate::editor_dark_theme(), 1.0),
        ("light-125", crate::editor_light_theme(), 1.25),
        ("dark-150", crate::editor_dark_theme(), 1.5),
        ("light-200", crate::editor_light_theme(), 2.0),
    ] {
        crate::set_theme(theme.clone());
        let mut settings = UiRuntime::new(EditorSettingsWindow::new(model.clone(), 1040., 820.));
        let mut ctx = UIRenderContext::new_with_scale_factor(
            (1040.0 * scale) as u32,
            (820.0 * scale) as u32,
            scale,
            theme.clone(),
            Arc::clone(device),
            Arc::clone(queue),
        )
        .unwrap();
        settings.render(&mut ctx);
        save(
            output,
            &format!("vscode-settings-{name}.png"),
            &ctx,
            device,
            queue,
        );
        click(&mut settings, Point::new(1040. - 73., 28.));
        ctx.clear();
        settings.render(&mut ctx);
        save(
            output,
            &format!("vscode-settings-json-{name}.png"),
            &ctx,
            device,
            queue,
        );
        let mut view = EditorWorkbench::new_with_profile(1440., 900., profile);
        view.enable_project_browser("XOR");
        let files = [
            ("src", true),
            ("assets", true),
            ("docs", true),
            ("project.xp", false),
            ("README.md", false),
            ("settings.json", false),
            ("Part.xm", false),
            ("Surface.mat", false),
            ("Assembly.prefab", false),
            ("Terrain.heightfield", false),
        ];
        view.publish_project_directory(crate::EditorProjectDirectoryPage {
            path: String::new(),
            offset: 0,
            total: files.len(),
            next_offset: None,
            entries: files
                .into_iter()
                .map(|(name, directory)| crate::EditorProjectEntry {
                    path: name.into(),
                    name: name.into(),
                    directory,
                    byte_len: 42,
                })
                .collect(),
        });
        view.open_text_document("README.md","# Xor 统一工作区\n\n场景、建模和通用资源使用同一项目目录。\n\n此图为原生外壳绘制夹具；实际代码与Markdown由Monaco/WebView2呈现。\n".into());
        view.update_transform(&Transform2D::identity());
        view.layout();
        view.activate_panel_tab("ai_assistant");
        assert!(
            view.visible_panel_keys()
                .iter()
                .any(|key| key == "ai_assistant")
        );
        view.set_ai_model(crate::EditorAiModel {
            conversation_title: "新建对话".into(),
            active_agent_title: "通用助手".into(),
            model_label: "未配置模型".into(),
            ..Default::default()
        });
        let explorer = panel(&view, "explorer", 1440., 900.);
        let header = Point::new(
            explorer.right() - 80.,
            explorer.y + crate::core::dock::DOCK_TAB_BAR_HEIGHT + 11.,
        );
        let mut runtime = UiRuntime::new(view);
        runtime.dispatch_event(&UiEvent::pointer_move(header));
        let mut ctx = UIRenderContext::new_with_scale_factor(
            (1440.0 * scale) as u32,
            (900.0 * scale) as u32,
            scale,
            theme,
            Arc::clone(device),
            Arc::clone(queue),
        )
        .unwrap();
        runtime.render(&mut ctx);
        save(
            output,
            &format!("vscode-workbench-hover-{name}.png"),
            &ctx,
            device,
            queue,
        );
        for key in [crate::KeyCode::F10, crate::KeyCode::Right] {
            runtime.dispatch_event(&UiEvent::key_down(key));
        }
        ctx.clear();
        runtime.render(&mut ctx);
        save(
            output,
            &format!("vscode-file-new-{name}.png"),
            &ctx,
            device,
            queue,
        );
        for _ in 0..2 {
            runtime.dispatch_event(&UiEvent::key_down(crate::KeyCode::Escape));
        }
        click(&mut runtime, Point::new(explorer.x + 45., header.y));
        ctx.clear();
        runtime.render(&mut ctx);
        save(
            output,
            &format!("vscode-workbench-collapsed-{name}.png"),
            &ctx,
            device,
            queue,
        );
        click(&mut runtime, Point::new(explorer.x + 45., header.y));
        let new_file = Point::new(explorer.right() - 80., header.y);
        click(&mut runtime, new_file);
        ctx.clear();
        runtime.render(&mut ctx);
        save(
            output,
            &format!("vscode-workbench-inline-{name}.png"),
            &ctx,
            device,
            queue,
        );
        let _ = root(&mut runtime).take_host_commands();
    }
}
