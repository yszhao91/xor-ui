//! 原私有几何和作者快照；只在绘制封口后适配物理附件，沿原capture管线回读。
use super::*;
use crate::{Point, SemanticIcon, ToolbarGroupStyle, Transform2D};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Original {
    pub(super) search: ComponentId,
    pub(super) toolbar: ComponentId,
    pub(super) draft: String,
    generation: u64,
    selection: Option<(usize, usize)>,
    caret: usize,
    pub(super) history: (bool, bool),
    pub(super) preedit: Option<String>,
    pub(super) ime_cursor: Option<usize>,
}

pub(super) fn root(runtime: &mut UiRuntime) -> &mut CommandShelf {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
pub(super) fn runtime(width: f32) -> UiRuntime {
    let mut value = CommandShelf::default();
    value.set_items(vec![
        CommandPaletteItem::new("first/a", "第一工具")
            .icon(SemanticIcon::Line)
            .tool_group("first", "第一类", ToolbarGroupStyle::IconsOnly),
        CommandPaletteItem::new("second/b", "第二工具")
            .icon(SemanticIcon::Circle)
            .tool_group("second", "第二类", ToolbarGroupStyle::IconAndText),
    ]);
    value.set_context("Sidebar · 原分类/原Toolbar");
    value.set_bounds(Rect::new(24., 24., width, 640.));
    value.update_transform(&Transform2D::identity());
    UiRuntime::new(value)
}
pub(super) fn center(rect: Rect) -> Point {
    Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5)
}
pub(super) fn search_point(runtime: &mut UiRuntime) -> Point {
    let value = root(runtime);
    center(value.transform.local_rect_to_world(value.search_rect()))
}
pub(super) fn category_target(runtime: &mut UiRuntime) -> (Option<String>, Rect) {
    let value = root(runtime);
    let (name, rect) = value.category_layout().0.into_iter().nth(1).unwrap();
    assert!(name.is_some() && rect.width > 16. && rect.height > 12.);
    (name, value.transform.local_rect_to_world(rect))
}
pub(super) fn observe(runtime: &mut UiRuntime) -> Original {
    let value = root(runtime);
    Original {
        search: value.search.id(),
        toolbar: value.content.borrow().toolbar.focus_id(),
        draft: value.search.value().to_owned(),
        generation: value.search.content_generation(),
        selection: value.search.selection(),
        caret: value.search.caret_grapheme_index(),
        history: (value.search.can_undo_text(), value.search.can_redo_text()),
        preedit: value.search.ime_state.preedit.clone(),
        ime_cursor: value.search.ime_state.cursor,
    }
}
pub(super) fn assert_original(
    runtime: &mut UiRuntime,
    expected: &Original,
    category: Option<&str>,
) {
    assert_eq!(
        &observe(runtime),
        expected,
        "分类不得重建/改写原Input、草稿、选区、光标、代次、历史或IME"
    );
    assert_eq!(root(runtime).selected_category(), category);
}
pub(super) fn dispatch(runtime: &mut UiRuntime, event: UiEvent) {
    let outcome = runtime.dispatch_event(&event);
    assert!(outcome.application_actions.is_empty());
    assert!(outcome.clipboard_commands.is_empty());
    assert!(
        root(runtime).take_invoked_action().is_none(),
        "分类不应执行领域工具"
    );
}
pub(super) fn click(runtime: &mut UiRuntime, point: Point) {
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        dispatch(runtime, event);
    }
}
pub(super) fn frame(
    runtime: &mut UiRuntime,
    ctx: &mut UIRenderContext,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
) -> Vec<u8> {
    ctx.clear();
    let bounds = Rect::new(0., 0., ctx.width as f32, ctx.height as f32);
    ctx.fill_rounded_rect(
        bounds,
        bounds.width,
        bounds.height,
        0.,
        ctx.theme.colors.bg_container,
    );
    runtime.render(ctx);
    // 与tool_groups.fixture.frame相同：布局/文字先看逻辑尺寸，回读附件才临时物理化。
    let logical = (ctx.width, ctx.height);
    ctx.width = (logical.0 as f32 * ctx.scale_factor) as u32;
    ctx.height = (logical.1 as f32 * ctx.scale_factor) as u32;
    let pixels = crate::core::renderer::capture_test_pixels(device, queue, ctx);
    (ctx.width, ctx.height) = logical;
    pixels
}
pub(super) fn save(output: &str, name: &str, ctx: &UIRenderContext, pixels: &[u8]) {
    let target = Path::new(output).join(name);
    assert!(!target.exists(), "不得覆盖旧帧");
    image::save_buffer(
        target,
        pixels,
        (ctx.width as f32 * ctx.scale_factor) as u32,
        (ctx.height as f32 * ctx.scale_factor) as u32,
        image::ColorType::Rgba8,
    )
    .unwrap();
}
pub(super) fn background_patch(ctx: &UIRenderContext, pixels: &[u8], actual: Rect) -> Vec<u8> {
    let width = (ctx.width as f32 * ctx.scale_factor) as usize;
    let height = (ctx.height as f32 * ctx.scale_factor) as usize;
    assert_eq!(pixels.len(), width * height * 4);
    // 原世界rect内部左背景条，避开原4px圆角和8px文字起点；不是另一份控件命中公式。
    let x0 = ((actual.x + 4.) * ctx.scale_factor).ceil() as usize;
    let x1 = ((actual.x + 6.) * ctx.scale_factor).floor() as usize;
    let y0 = ((actual.y + 6.) * ctx.scale_factor).ceil() as usize;
    let y1 = ((actual.bottom() - 6.) * ctx.scale_factor).floor() as usize;
    assert!(x0 < x1 && y0 < y1 && x1 <= width && y1 <= height);
    (y0..y1)
        .flat_map(|y| {
            pixels[(y * width + x0) * 4..(y * width + x1) * 4]
                .iter()
                .copied()
        })
        .collect()
}
