//! 真实工作台单层文件栏/侧栏与面板图标回读；不冒充原生窗口或领域像素。
use super::{UIRenderContext, draw};
use crate::{
    Component, EditorSceneDocument, EditorSceneDocumentModel, EditorWorkbench,
    EditorWorkbenchProfile, Point, SemanticIcon,
};
use std::{path::Path, sync::Arc};
pub(super) fn capture(
    output: &str,
    profile: EditorWorkbenchProfile,
    device: &Arc<wgpu::Device>,
    queue: &Arc<wgpu::Queue>,
) {
    for (name, theme, scale) in [
        ("light", crate::editor_light_theme(), 1.0),
        ("dark", crate::editor_dark_theme(), 1.0),
        ("light-125", crate::editor_light_theme(), 1.25),
        ("dark-150", crate::editor_dark_theme(), 1.5),
    ] {
        crate::set_theme(theme.clone());
        let mut w = EditorWorkbench::new_with_profile(1440., 900., profile);
        w.enable_project_browser("mixed-workbench");
        w.set_scene_documents(EditorSceneDocumentModel {
            active_id: "assembly".into(),
            documents: vec![
                EditorSceneDocument::new("main", "Main", "Assets/Scenes/Main.xs", false),
                EditorSceneDocument::new(
                    "building",
                    "Building",
                    "Assets/Scenes/Building.xs",
                    false,
                ),
                EditorSceneDocument::new(
                    "assembly",
                    "GearPair",
                    "Assets/Assemblies/GearPair.xa",
                    true,
                ),
            ],
            ..Default::default()
        });
        w.layout();
        w.open_text_document("README.md", "# 混合项目".into());
        w.activate_panel_tab("document:assembly");
        w.layout();
        let (width, height) = ((1440. * scale) as u32, (900. * scale) as u32);
        let mut ctx = UIRenderContext::new_with_scale_factor(
            width,
            height,
            scale,
            theme.clone(),
            device.clone(),
            queue.clone(),
        )
        .unwrap();
        Component::render(&mut w, &mut ctx);
        for (index, icon) in [
            SemanticIcon::Relations,
            SemanticIcon::Tasks,
            SemanticIcon::FileExchange,
        ]
        .into_iter()
        .enumerate()
        {
            assert!(ctx.draw_semantic_icon(
                icon,
                Point::new(820. + index as f32 * 44., 74.),
                24.,
                theme.colors.text_primary
            ));
        }
        let pixels = draw::capture(device, queue, &ctx);
        image::save_buffer(
            Path::new(output).join(format!("file-tabs-{name}.png")),
            &pixels,
            width,
            height,
            image::ColorType::Rgba8,
        )
        .unwrap();
        std::fs::write(Path::new(output).join(format!("file-tabs-{name}.json")), serde_json::to_vec_pretty(&serde_json::json!({
            "layout":w.dock_layout_snapshot(),"visible_tabs":w.visible_tab_keys(),
            "scope":"真实工作台组件/生产UI Shader；无Monaco、领域Pass或原生窗口像素；三面板图标在测试覆盖层单列审查"})).unwrap()).unwrap();
        w.open_resource_document("Assets/Media/Unknown.bin", 7);
        w.activate_panel_tab("inspector");
        let mut ctx = UIRenderContext::new_with_scale_factor(
            width,
            height,
            scale,
            theme,
            device.clone(),
            queue.clone(),
        )
        .unwrap();
        Component::render(&mut w, &mut ctx);
        let pixels = draw::capture(device, queue, &ctx);
        image::save_buffer(
            Path::new(output).join(format!("file-resource-{name}.png")),
            &pixels,
            width,
            height,
            image::ColorType::Rgba8,
        )
        .unwrap();
    }
}
