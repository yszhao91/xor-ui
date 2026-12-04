//! 原CAD事实→原Toolbar→原SVG/字体/GPU回读；不替代完整CAD场景交互。
use super::{UIRenderContext, draw};
use crate::{
    Component, Point, Rect, SemanticIcon as I, Toolbar, ToolbarAppearance, ToolbarConfig,
    ToolbarGroupStyle as S, ToolbarItem, Transform2D, UiEvent, UiRuntime,
};
use std::{path::Path, sync::Arc};

fn source() -> (String, Vec<serde_json::Value>) {
    let path = std::env::var("XOR_CAD_ICON_PRODUCER_OUTPUT").expect("须先运行原CAD producer导出");
    let data: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(data["schema"], "xor.cad.icon-producer-observation/v1");
    assert_eq!(data["head"], "178fe172cfbc1db8337623b6d3f5212d7aa1d137");
    assert_eq!(
        data["source_product_sha256"],
        "e804eab4d828d524fc16a7f52b36f1d3c3a26a384fd738b08a4cace3a7d6f379"
    );
    let rows = data["rows"].as_array().unwrap().clone();
    assert_eq!(rows.len(), 5);
    let mut seen = std::collections::HashSet::new();
    for row in &rows {
        let key = row["producer_key"].as_str().unwrap();
        assert!(seen.insert(key));
        let expected = match key {
            "assembly_body_force" => I::Move3D,
            "assembly_body_torque" | "assembly_angular_impulse" => I::Rotate3D,
            "frame_cut_list" => I::NativeTable,
            "uv_undo" => I::Undo,
            _ => panic!("不是本次原producer观测"),
        };
        let icon: I = serde_json::from_value(row["icon"].clone()).unwrap();
        assert_eq!(icon, expected);
        let actual = crate::core::icon::IconData::from_semantic(icon, 16).unwrap();
        assert!(
            matches!(actual.icon_type, crate::core::icon::IconType::Semantic(value) if value == icon)
        );
        assert!(!row["actual_key"].as_str().unwrap().is_empty());
        assert!(!row["label"].as_str().unwrap().is_empty());
        assert_eq!(row["tooltip"], row["label"]);
    }
    (path, rows)
}
fn toolbar(rows: &[serde_json::Value], style: S) -> Toolbar {
    let mut items = Vec::new();
    let mut group = String::new();
    for row in rows {
        let id = row["group_id"].as_str().unwrap();
        if group != id {
            items.push(
                ToolbarItem::group(id, row["group_label"].as_str().unwrap(), style).active(true),
            );
            group = id.into();
        }
        items.push(
            ToolbarItem::button(
                row["actual_key"].as_str().unwrap(),
                row["label"].as_str().unwrap(),
                row["width"].as_f64().unwrap() as f32,
            )
            .icon(serde_json::from_value(row["icon"].clone()).unwrap())
            .tooltip(row["tooltip"].as_str().unwrap())
            .disabled(row["disabled"].as_bool().unwrap())
            .active(row["active"].as_bool().unwrap()),
        );
    }
    let mut toolbar = Toolbar::with_config(
        items,
        ToolbarConfig {
            appearance: ToolbarAppearance::GroupFlow,
            icon_size: 16.0,
            padding_x: 4.0,
            gap: 4.0,
            show_surface: false,
            show_tooltips: false,
            ..Default::default()
        },
    )
    .position(24.0, 24.0)
    .size(672.0, 360.0);
    toolbar.update_transform(&Transform2D::identity());
    toolbar
}
fn frame(
    runtime: &mut UiRuntime,
    ctx: &mut UIRenderContext,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
) -> Vec<u8> {
    ctx.clear();
    ctx.fill_rounded_rect(
        Rect::new(0.0, 0.0, 720.0, 420.0),
        720.0,
        420.0,
        0.0,
        ctx.theme.colors.bg_container,
    );
    runtime.render(ctx);
    let logical = (ctx.width, ctx.height);
    ctx.width = (logical.0 as f32 * ctx.scale_factor) as u32;
    ctx.height = (logical.1 as f32 * ctx.scale_factor) as u32;
    let pixels = draw::capture(device, queue, ctx);
    (ctx.width, ctx.height) = logical;
    pixels
}
fn save(output: &Path, name: &str, scale: f32, pixels: &[u8]) {
    image::save_buffer(
        output.join(name),
        pixels,
        (720.0 * scale) as u32,
        (420.0 * scale) as u32,
        image::ColorType::Rgba8,
    )
    .unwrap();
}
#[test]
#[ignore = "真实GPU：须先导出原CAD producer事实；浅深/1x2x/两种组风格和真实Tooltip"]
fn cad_original_producer_toolbar_icons_visual_capture() {
    let (source_path, rows) = source();
    let output = std::env::var("XOR_EDITOR_UI_CAPTURE_DIR").expect("须指定独占输出目录");
    let output = Path::new(&output);
    std::fs::create_dir_all(output).unwrap();
    let backend = std::env::var("XOR_RENDER_TEST_BACKEND").unwrap();
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: match backend.as_str() {
            "dx12" => wgpu::Backends::DX12,
            "vulkan" => wgpu::Backends::VULKAN,
            _ => panic!("未知后端"),
        },
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let (device, queue) = (Arc::new(device), Arc::new(queue));
    let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let mut records = Vec::new();
    for (theme_name, theme) in [
        ("light", crate::editor_light_theme()),
        ("dark", crate::editor_dark_theme()),
    ] {
        for scale in [1.0, 2.0] {
            for (style_name, style) in [("icons", S::IconsOnly), ("labels", S::IconAndText)] {
                crate::set_theme(theme.clone());
                let mut runtime = UiRuntime::new(toolbar(&rows, style));
                let mut ctx = UIRenderContext::new_with_scale_factor(
                    720,
                    420,
                    scale,
                    theme.clone(),
                    device.clone(),
                    queue.clone(),
                )
                .unwrap();
                let name = format!("{theme_name}-{}-{style_name}", (scale * 100.0) as u32);
                let normal = frame(&mut runtime, &mut ctx, &device, &queue);
                assert!(
                    ctx.image_renderer.data.vertices.len() >= 20,
                    "五个实际图标须进入原图片管线"
                );
                save(output, &format!("{name}-normal.png"), scale, &normal);
                let mut geometry = Vec::new();
                for row in &rows {
                    let root = runtime
                        .root_mut()
                        .as_any_mut()
                        .downcast_mut::<Toolbar>()
                        .unwrap();
                    let rect = root.item_rect(row["actual_key"].as_str().unwrap()).unwrap();
                    assert!(
                        rect.x >= 0.0
                            && rect.right() <= root.size.0
                            && rect.y >= 0.0
                            && rect.bottom() <= root.size.1
                    );
                    geometry.push(serde_json::json!({"key":row["producer_key"],"rect":[rect.x,rect.y,rect.width,rect.height]}));
                    if row["producer_key"] == "assembly_body_force" {
                        continue;
                    }
                    let (x, y) = root
                        .transform()
                        .world_transform
                        .transform_point(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5);
                    root.config.show_tooltips = false;
                    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(x, y)));
                    let hover = frame(&mut runtime, &mut ctx, &device, &queue);
                    let count = ctx.text_renderer.data.vertices.len();
                    runtime
                        .root_mut()
                        .as_any_mut()
                        .downcast_mut::<Toolbar>()
                        .unwrap()
                        .config
                        .show_tooltips = true;
                    let tooltip = frame(&mut runtime, &mut ctx, &device, &queue);
                    assert!(
                        ctx.text_renderer.data.vertices.len() > count,
                        "真实Tooltip须产生原名称字形"
                    );
                    assert_ne!(
                        hover, tooltip,
                        "像素变化只证实Tooltip绘制，不能代替语义或看图"
                    );
                    save(
                        output,
                        &format!(
                            "{name}-{}-tooltip.png",
                            row["producer_key"].as_str().unwrap()
                        ),
                        scale,
                        &tooltip,
                    );
                    assert!(
                        runtime
                            .root_mut()
                            .as_any_mut()
                            .downcast_mut::<Toolbar>()
                            .unwrap()
                            .take_clicked_key()
                            .is_none()
                    );
                }
                records.push(serde_json::json!({"case":name,"scale":scale,"style":style_name,"geometry":geometry,"targets":4,"reference":1,"png":5}));
            }
        }
    }
    crate::reset_theme();
    assert!(pollster::block_on(validation.pop()).is_none());
    std::fs::write(output.join("cad-icon-visual.json"),serde_json::to_vec_pretty(&serde_json::json!({
        "backend":backend,"adapter":format!("{:?}",adapter.get_info()),"source_path":source_path,
        "source_product":"e804eab4d828d524fc16a7f52b36f1d3c3a26a384fd738b08a4cace3a7d6f379",
        "scope":"真实CAD观测→原Toolbar/实际SVG/字体/GPU；非完整CAD场景/原生输入/性能", "cases":records,"png_count":40,
    })).unwrap()).unwrap();
}
