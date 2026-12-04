//! 可选的真实产品吸附设置与场景菜单视觉证据，不启动外部场景渲染。
use super::{UIRenderContext, draw, fixture};
use crate::{
    Component, EditorSettingsWindow, EditorWorkbench, EditorWorkbenchProfile, Point, Transform2D,
    UiEvent,
};
use std::{path::Path, sync::Arc};

pub(super) fn capture(
    output: &str,
    profile: EditorWorkbenchProfile,
    device: &Arc<wgpu::Device>,
    queue: &Arc<wgpu::Queue>,
) {
    let path = Path::new(output).join("settings-model.json");
    if !path.is_file() {
        return;
    }
    let model: crate::EditorSettingsModel =
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    for (name, theme) in [
        ("light", crate::editor_light_theme()),
        ("dark", crate::editor_dark_theme()),
    ] {
        crate::set_theme(theme.clone());
        let mut settings = EditorSettingsWindow::new(model.clone(), 840.0, 960.0);
        settings.update_transform(&Transform2D::identity());
        let mut ctx = UIRenderContext::new_with_scale_factor(
            840,
            960,
            1.0,
            theme.clone(),
            Arc::clone(device),
            Arc::clone(queue),
        )
        .unwrap();
        Component::render(&mut settings, &mut ctx);
        save(
            output,
            &format!("snapping-settings-{name}.png"),
            &ctx,
            device,
            queue,
        );
        let mut workbench = EditorWorkbench::new_with_profile(1280.0, 800.0, profile);
        fixture::populate(&workbench);
        workbench.update_transform(&Transform2D::identity());
        let mut ctx = UIRenderContext::new_with_scale_factor(
            1280,
            800,
            1.0,
            theme,
            Arc::clone(device),
            Arc::clone(queue),
        )
        .unwrap();
        Component::handle_event(
            &mut workbench,
            &mut crate::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(350.0, 15.0)),
        );
        Component::render(&mut workbench, &mut ctx);
        save(
            output,
            &format!("snapping-menu-{name}.png"),
            &ctx,
            device,
            queue,
        );
    }
}

fn save(
    output: &str,
    name: &str,
    ctx: &UIRenderContext,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
) {
    let pixels = draw::capture(device, queue, ctx);
    image::save_buffer(
        Path::new(output).join(name),
        &pixels,
        ctx.width,
        ctx.height,
        image::ColorType::Rgba8,
    )
    .unwrap();
}
