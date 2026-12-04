//! 原菜单行的实际图片四点与SVG参考回读；不复制命中或图标渲染算法。
use super::*;

pub(super) fn center(rect: Rect) -> Point {
    Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5)
}

pub(super) fn click(runtime: &mut UiRuntime, rect: Rect) {
    let point = center(rect);
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        runtime.dispatch_event(&event);
    }
}

pub(super) fn layout(runtime: &mut UiRuntime, ctx: &mut UIRenderContext) {
    ctx.clear();
    let bounds = Rect::new(0.0, 0.0, WIDTH as f32, HEIGHT as f32);
    ctx.fill_rounded_rect(
        bounds,
        bounds.width,
        bounds.height,
        0.0,
        ctx.theme.colors.bg_container,
    );
    runtime.render(ctx);
}

fn crop(pixels: &[u8], rect: Rect, scale: f32) -> Vec<u8> {
    let [x, y, width, height] =
        [rect.x, rect.y, rect.width, rect.height].map(|value| value * scale);
    assert!(
        [x, y, width, height]
            .iter()
            .all(|value| value.fract() == 0.0)
    );
    assert!(x >= 0.0 && y >= 0.0 && x + width <= WIDTH as f32 * scale);
    assert!(y + height <= HEIGHT as f32 * scale);
    let (stride, x, y, width, height) = (
        (WIDTH as f32 * scale) as usize * 4,
        x as usize * 4,
        y as usize,
        width as usize * 4,
        height as usize,
    );
    (y..y + height)
        .flat_map(|row| {
            pixels[row * stride + x..row * stride + x + width]
                .iter()
                .copied()
        })
        .collect()
}

pub(super) fn capture_target(
    runtime: &mut UiRuntime,
    ctx: &mut UIRenderContext,
    gpu: (&wgpu::Device, &wgpu::Queue),
    row: Rect,
    svg: &str,
    command: &str,
    output: &Path,
) -> serde_json::Value {
    let (device, queue) = gpu;
    layout(runtime, ctx);
    // 直接读取原image管线生成的四顶点，图标位置不由观察器重新推导。
    let quads = ctx.image_renderer.data.vertices.as_chunks::<4>().0;
    let matches: Vec<_> = quads
        .iter()
        .filter(|quad| {
            quad.iter()
                .all(|vertex| row.contains(Point::new(vertex.position[0], vertex.position[1])))
        })
        .collect();
    assert_eq!(matches.len(), 1, "命令行必须恰有一个真实图标quad");
    let quad = matches[0];
    let source = Rect::new(
        quad[0].position[0],
        quad[0].position[1],
        quad[2].position[0] - quad[0].position[0],
        quad[2].position[1] - quad[0].position[1],
    );
    assert_eq!((source.width, source.height), (16.0, 16.0));
    let uv = quad.map(|vertex| vertex.uv);
    assert_eq!(quad[0].color, ctx.theme.colors.text_primary);
    let reference = Rect::new(WIDTH as f32 - 64.0, source.y, 16.0, 16.0);
    ctx.fill_rounded_rect(reference, 16.0, 16.0, 0.0, ctx.theme.colors.component_hover);
    let raw = crate::core::icon::IconData::from_svg(svg, 48).unwrap();
    ctx.draw_icon(
        &raw,
        Point::new(reference.x, reference.y),
        16.0,
        ctx.theme.colors.text_primary,
    );
    ctx.draw_text(
        &format!("{command} · 原SVG参考 →"),
        Point::new(WIDTH as f32 - 360.0, source.y + 28.0),
        crate::TextAlign::Left,
        crate::TextBaseline::Top,
        ctx.theme.colors.text_primary,
        13.0,
    );
    let glyph_vertices = ctx.text_renderer.data.vertices.len();
    assert!(glyph_vertices > 0);
    // 布局/命中始终看逻辑尺寸，仅原capture附件封口临时使用物理像素。
    let logical = (ctx.width, ctx.height);
    ctx.width = (WIDTH as f32 * ctx.scale_factor) as u32;
    ctx.height = (HEIGHT as f32 * ctx.scale_factor) as u32;
    let pixels = draw::capture(device, queue, ctx);
    (ctx.width, ctx.height) = logical;
    image::save_buffer(
        output,
        &pixels,
        (WIDTH as f32 * ctx.scale_factor) as u32,
        (HEIGHT as f32 * ctx.scale_factor) as u32,
        image::ColorType::Rgba8,
    )
    .unwrap();
    let actual_crop = crop(&pixels, source, ctx.scale_factor);
    assert_eq!(actual_crop, crop(&pixels, reference, ctx.scale_factor));
    assert!(
        actual_crop
            .as_chunks::<4>()
            .0
            .iter()
            .any(|pixel| pixel != &actual_crop[..4])
    );
    serde_json::json!({
        "command":command,"row":row,"icon_quad":source,"uv":uv,
        "raw_reference":reference,"rgba_crop_equal":true,"glyph_vertices":glyph_vertices,
        "font_paths":ctx.text_renderer.font_system.as_ref().unwrap().font_paths(),
        "png":output.file_name().unwrap().to_string_lossy()
    })
}
