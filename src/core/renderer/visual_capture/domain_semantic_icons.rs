//! 原语义图标、Toolbar、主题与GPU Pass的实际像素审查；不冒充完整CAD文件交互。
use super::{UIRenderContext, draw};
use crate::{
    Component, Rect, SemanticIcon as I, Toolbar, ToolbarAppearance, ToolbarConfig,
    ToolbarGroupStyle as S, ToolbarItem, Transform2D, UiRuntime,
};
use std::{path::Path, sync::Arc};

#[test]
#[ignore = "需要真实GPU；专业尺寸/文档/FPS诊断原SVG的两种按钮风格、主题和DPI"]
fn domain_and_document_semantic_icons_visual_capture() {
    let output = std::env::var("XOR_EDITOR_UI_CAPTURE_DIR").expect("须设置独占证据目录");
    std::fs::create_dir_all(&output).unwrap();
    let backend = std::env::var("XOR_RENDER_TEST_BACKEND").unwrap_or_else(|_| "dx12".into());
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: match backend.as_str() {
            "dx12" => wgpu::Backends::DX12,
            "vulkan" => wgpu::Backends::VULKAN,
            _ => panic!("未知GPU后端"),
        },
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let (device, queue) = (Arc::new(device), Arc::new(queue));
    let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let icons = [
        (I::DistanceDimension, "距离"),
        (I::AngleDimension, "角度"),
        (I::TangentExternal, "外切"),
        (I::Back, "返回"),
        (I::Replace, "替换"),
        (I::WordWrap, "自动换行"),
        (I::FormatDocument, "格式化文档"),
        (I::Performance, "帧率 FPS"),
        (I::Eraser, "擦除所选边"),
    ];
    let catalog: std::collections::BTreeMap<String, String> =
        serde_json::from_str(include_str!("../../../../icons/vendor/codicons.json")).unwrap();
    assert_eq!(
        crate::IconData::from_semantic(I::Performance, 24)
            .unwrap()
            .pixels,
        crate::IconData::from_svg(&catalog["dashboard"], 24)
            .unwrap()
            .pixels,
        "FPS须使用已审查的原仪表SVG，不能悄悄回退为问号",
    );
    for (name, theme) in [
        ("light", crate::editor_light_theme()),
        ("dark", crate::editor_dark_theme()),
    ] {
        for scale in [1.0, 1.25, 1.5, 2.0] {
            crate::set_theme(theme.clone());
            let mut items = Vec::new();
            for (id, label, style) in [
                ("review.icons", "紧凑图标", S::IconsOnly),
                ("review.labels", "图标＋文字", S::IconAndText),
            ] {
                items.push(ToolbarItem::group(id, label, style).active(true));
                for (icon, label) in icons {
                    items.push(
                        ToolbarItem::button(format!("{id}/{}", icon.key()), label, 150.0)
                            .icon(icon)
                            .tooltip(label),
                    );
                }
            }
            let mut toolbar = Toolbar::with_config(
                items,
                ToolbarConfig {
                    appearance: ToolbarAppearance::GroupFlow,
                    ..Default::default()
                },
            )
            .position(24.0, 24.0)
            .size(550.0, 0.0);
            // 分组换行高度由同一 Toolbar 计算，最后一行也须位于背景和命中域内。
            toolbar.size.1 = toolbar.content_height();
            assert!(toolbar.size.1 + 24.0 <= 320.0);
            for (_, item) in toolbar.layout_items() {
                assert!(item.bottom() <= toolbar.size.1 && item.right() <= toolbar.size.0);
            }
            toolbar.update_transform(&Transform2D::identity());
            let mut runtime = UiRuntime::new(toolbar);
            let mut ctx = UIRenderContext::new_with_scale_factor(
                600,
                320,
                scale,
                theme.clone(),
                device.clone(),
                queue.clone(),
            )
            .unwrap();
            let rect = Rect::new(0.0, 0.0, 600.0, 320.0);
            ctx.fill_rounded_rect(
                rect,
                rect.width,
                rect.height,
                0.0,
                theme.colors.bg_container,
            );
            runtime.render(&mut ctx);
            assert!(!ctx.image_renderer.data.vertices.is_empty());
            assert!(!ctx.text_renderer.data.vertices.is_empty());
            // 绘制封口后才适配原回读附件尺寸，布局/图标栅格化始终看逻辑尺寸。
            ctx.width = (600.0 * scale) as u32;
            ctx.height = (320.0 * scale) as u32;
            image::save_buffer(
                Path::new(&output).join(format!(
                    "semantic-icons-{name}-{}.png",
                    (scale * 100.0) as u32
                )),
                &draw::capture(&device, &queue, &ctx),
                ctx.width,
                ctx.height,
                image::ColorType::Rgba8,
            )
            .unwrap();
        }
    }
    assert!(pollster::block_on(validation.pop()).is_none());
    std::fs::write(
        Path::new(&output).join("semantic-icons.json"),
        serde_json::to_vec_pretty(&serde_json::json!({
            "adapter":format!("{:?}",adapter.get_info()), "backend":backend,
            "icons": icons.map(|(icon,_)|icon.key()),
            "scope":"实际原Toolbar/语义SVG/字体/主题GPU像素；非CAD生产交互或性能",
        }))
        .unwrap(),
    )
    .unwrap();
}
