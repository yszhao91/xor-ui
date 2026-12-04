//! 原Renderer回读与原图片quad观察；参考栏不是产品20逻辑px或Tooltip能力。
use super::*;
use crate::general::StyledIcon;
use crate::{StyleProps, TextAlign, TextBaseline};

pub(super) fn layout(runtime: &mut UiRuntime, ctx: &mut UIRenderContext) {
    ctx.clear();
    let color = ctx.theme.colors.bg_container;
    ctx.fill_rounded_rect(
        Rect::new(0.0, 0.0, WIDTH as f32, HEIGHT as f32),
        WIDTH as f32,
        HEIGHT as f32,
        0.0,
        color,
    );
    runtime.render(ctx);
}
fn rect(quad: &[crate::core::renderer::TextVertex; 4]) -> Rect {
    Rect::new(
        quad[0].position[0],
        quad[0].position[1],
        quad[2].position[0] - quad[0].position[0],
        quad[2].position[1] - quad[0].position[1],
    )
}
pub(super) fn assert_original_icon_quad(ctx: &UIRenderContext, bounds: Rect, key: &str) {
    let count = ctx
        .image_renderer
        .data
        .vertices
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|quad| {
            quad.iter()
                .all(|v| bounds.contains(Point::new(v.position[0], v.position[1])))
                && (rect(quad).width - 16.0).abs() < 0.01
                && (rect(quad).height - 16.0).abs() < 0.01
        })
        .count();
    assert_eq!(count, 1, "原命令/文件行恰有一个16逻辑px图标：{key}");
}
pub(super) fn reference_rail(
    ctx: &mut UIRenderContext,
    geometry: &[fixture::FileGeometry],
) -> serde_json::Value {
    ctx.with_render_layer(crate::core::RenderLayer::POPOVER, |ctx| {
        rail_content(ctx, geometry)
    })
}
fn rail_content(
    ctx: &mut UIRenderContext,
    geometry: &[fixture::FileGeometry],
) -> serde_json::Value {
    let original = ctx.image_renderer.data.vertices.as_chunks::<4>().0.to_vec();
    let mut records = Vec::new();
    let color = ctx.theme.colors.text_primary;
    ctx.fill_rounded_rect(
        Rect::new(650.0, 720.0, 760.0, 128.0),
        760.0,
        128.0,
        0.0,
        ctx.theme.colors.bg_container,
    );
    ctx.draw_text(
        "参考栏：原StyledIcon 16/20逻辑px；上方为实际产品16px文件表面",
        Point::new(660.0, 728.0),
        TextAlign::Left,
        TextBaseline::Top,
        color,
        12.0,
    );
    for (index, item) in geometry.iter().enumerate() {
        let icon = SemanticIcon::from_key(&item.icon).unwrap();
        let x = 670.0 + index as f32 * 180.0;
        let before = ctx.image_renderer.data.vertices.len();
        for (size, y) in [(16.0, 758.0), (20.0, 790.0)] {
            let mut view = StyledIcon::new(icon, size)
                .position(x, y)
                .style(StyleProps::new().color(color));
            view.render(ctx);
        }
        let reference = &ctx.image_renderer.data.vertices[before..before + 4];
        let uv: Vec<_> = reference.iter().map(|v| v.uv).collect();
        let matching = |bounds: Rect| {
            original
                .iter()
                .filter(|quad| {
                    quad.iter().map(|v| v.uv).eq(uv.iter().copied())
                        && quad
                            .iter()
                            .all(|v| bounds.contains(Point::new(v.position[0], v.position[1])))
                })
                .map(rect)
                .collect::<Vec<_>>()
        };
        let (tree, tab) = (matching(item.tree), matching(item.tab));
        assert_eq!(tree.len(), 1, "原树确实消费同一语义资源：{}", item.path);
        assert_eq!(tab.len(), 1, "原Tab确实消费同一语义资源：{}", item.path);
        for bounds in tree.iter().chain(&tab) {
            assert!((bounds.width - 16.0).abs() < 0.01 && (bounds.height - 16.0).abs() < 0.01);
        }
        ctx.draw_text(
            &item.path,
            Point::new(x + 28.0, 760.0),
            TextAlign::Left,
            TextBaseline::Top,
            color,
            12.0,
        );
        records.push(
            serde_json::json!({"path":item.path,"key":item.icon,"tree_quads":tree,
            "tab_quads":tab,"reference_sizes":[16,20],"uv":uv}),
        );
    }
    serde_json::json!(records)
}
pub(super) fn save(
    output: &Path,
    name: &str,
    ctx: &mut UIRenderContext,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
) {
    // 按原WgpuBackend逻辑尺寸合同布局，封口后才为旧capture附件临时切物理像素。
    let logical = (ctx.width, ctx.height);
    ctx.width = (logical.0 as f32 * ctx.scale_factor) as u32;
    ctx.height = (logical.1 as f32 * ctx.scale_factor) as u32;
    let pixels = draw::capture(device, queue, ctx);
    let physical = (ctx.width, ctx.height);
    (ctx.width, ctx.height) = logical;
    assert_eq!(pixels.len(), physical.0 as usize * physical.1 as usize * 4);
    image::save_buffer(
        output.join(name),
        &pixels,
        physical.0,
        physical.1,
        image::ColorType::Rgba8,
    )
    .unwrap();
}
