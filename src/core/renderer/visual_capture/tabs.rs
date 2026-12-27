//! 以生产渲染器核对四向标签的像素归属，正文与未发生切换的区域不应受影响。
use super::{UIRenderContext, draw};
use crate::{KeyCode, Tab, TabPlacement, Tabs, TabsConfig, Theme, UiEvent, UiRuntime};
use std::sync::Arc;

#[test]
#[ignore = "显式单线程 DX12 设备验收，输出目录可选"]
fn tab_selection_changes_only_inside_the_bar_at_all_dpi() {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::DX12,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    eprintln!("GPU {:?}", adapter.get_info());
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let (device, queue) = (Arc::new(device), Arc::new(queue));
    for scale in [1., 1.25, 1.5, 2.] {
        for (name, theme) in [("light", Theme::light()), ("dark", Theme::dark())] {
            let mut ctx = UIRenderContext::new_with_scale_factor(
                (480. * scale) as u32,
                (240. * scale) as u32,
                scale,
                theme.clone(),
                device.clone(),
                queue.clone(),
            )
            .unwrap();
            for placement in [
                TabPlacement::Start,
                TabPlacement::End,
                TabPlacement::Top,
                TabPlacement::Bottom,
            ] {
                let mut tabs = Tabs::new(
                    TabsConfig {
                        tab_placement: placement,
                        ..Default::default()
                    },
                    vec![
                        Tab::new("scene", "场景视图"),
                        Tab::new("asset", "资源管理").disabled(true),
                        Tab::new("inspect", "属性检查器"),
                        Tab::new("log", "输出日志"),
                    ],
                );
                tabs.size = (480., 240.);
                let body = tabs.get_content_bounds();
                let mut runtime = UiRuntime::new(tabs);
                runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
                let paint = |ctx: &mut UIRenderContext, rt: &mut UiRuntime| {
                    ctx.clear();
                    ctx.fill_rounded_rect(
                        crate::Rect::new(0., 0., 480., 240.),
                        480.,
                        240.,
                        0.,
                        theme.colors.bg_container,
                    );
                    rt.render(ctx);
                    draw::capture(&device, &queue, ctx)
                };
                let before = paint(&mut ctx, &mut runtime);
                let key = match placement {
                    TabPlacement::Start | TabPlacement::End => KeyCode::Down,
                    _ => KeyCode::Right,
                };
                assert!(runtime.dispatch_event(&UiEvent::key_down(key)).consumed);
                let after = paint(&mut ctx, &mut runtime);
                let mut changed = 0;
                for (i, (a, b)) in before
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .zip(after.as_chunks::<4>().0)
                    .enumerate()
                {
                    if a == b {
                        continue;
                    }
                    let x = (i % ctx.width as usize) as f32 / scale;
                    let y = (i / ctx.width as usize) as f32 / scale;
                    assert!(
                        !(x > body.x + 1.
                            && x < body.right() - 1.
                            && y > body.y + 1.
                            && y < body.bottom() - 1.),
                        "正文受污染 {name} {placement:?} {scale} ({x},{y})"
                    );
                    changed += 1;
                }
                assert!(
                    changed > 40,
                    "切换缺少可辨识的绘制变化 {name} {placement:?} {scale}"
                );
                if let Some(out) = std::env::var_os("XOR_EDITOR_UI_CAPTURE_DIR") {
                    let dir = std::path::Path::new(&out);
                    std::fs::create_dir_all(dir).unwrap();
                    image::save_buffer(
                        dir.join(format!("tabs-{name}-{placement:?}-{scale}.png")),
                        &after,
                        ctx.width,
                        ctx.height,
                        image::ColorType::Rgba8,
                    )
                    .unwrap();
                }
            }
        }
    }
}
