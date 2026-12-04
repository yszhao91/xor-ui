//! 原Shelf组头的真实GPU交互帧；只观察原组件，不造焦点、命中或目录状态。
use super::*;
use crate::{ComponentId, Input, WindowEvent};

const HEADER: &str = "toolbar/group/transform";

#[derive(Debug, PartialEq, Eq)]
struct OriginalControls {
    search: ComponentId,
    toolbar: ComponentId,
    draft: String,
    generation: u64,
    selection: Option<(usize, usize)>,
    caret: usize,
    history: (bool, bool),
    preedit: bool,
}

/// 首帧原render装配真实子组件变换后，只从同一原树读取身份与组头几何。
fn observe(runtime: &mut UiRuntime) -> (OriginalControls, Rect, bool) {
    let (mut input, mut toolbar) = (None, None);
    runtime.root_mut().visit_children_mut(&mut |child| {
        if let Some(value) = child.as_any_mut().downcast_mut::<Input>() {
            input = Some((
                value.id(),
                value.value().to_owned(),
                value.content_generation(),
                value.selection(),
                value.caret_grapheme_index(),
                (value.can_undo_text(), value.can_redo_text()),
                value.has_ime_preedit(),
            ));
        } else if let Some(value) = child.as_any_mut().downcast_mut::<Toolbar>() {
            let rect = value.item_rect(HEADER).expect("原目录必须有真实变换组头");
            let item = value.items.iter().find(|item| item.key == HEADER).unwrap();
            assert!(!item.disabled, "Shelf原组头必须实际可操作");
            assert_eq!(
                value.items.iter().any(|item| item.key == "move"),
                item.active
            );
            toolbar = Some((
                value.focus_id(),
                value.transform.local_rect_to_world(rect),
                item.active,
            ));
        }
    });
    let (search, draft, generation, selection, caret, history, preedit) =
        input.expect("原Shelf必须持同一个搜索Input");
    let (toolbar, rect, expanded) = toolbar.expect("原Shelf必须持唯一Toolbar");
    (
        OriginalControls {
            search,
            toolbar,
            draft,
            generation,
            selection,
            caret,
            history,
            preedit,
        },
        rect,
        expanded,
    )
}

fn assert_original(runtime: &mut UiRuntime, original: &OriginalControls, expanded: bool) {
    let (current, _, actual) = observe(runtime);
    assert_eq!(&current, original, "组头不能重建或改写原搜索作者/历史");
    assert_eq!(actual, expanded, "只由原Shelf改变组展开投影");
}

fn dispatch(runtime: &mut UiRuntime, event: UiEvent) {
    let outcome = runtime.dispatch_event(&event);
    assert!(
        outcome.application_actions.is_empty(),
        "组头不能触发领域动作"
    );
    assert!(outcome.clipboard_commands.is_empty());
    assert!(
        runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<CommandShelf>()
            .unwrap()
            .take_invoked_action()
            .is_none(),
        "不能把组头意图导出为工具命令"
    );
}

fn point(rect: Rect) -> Point {
    assert!(rect.width > 16.0 && rect.height > 0.0);
    Point::new(rect.x + 8.0, rect.y + rect.height * 0.5)
}

pub(super) fn capture(
    output: &str,
    name: &str,
    original_case_width: f32,
    ctx: &mut UIRenderContext,
    device: &Arc<wgpu::Device>,
    queue: &Arc<wgpu::Queue>,
) {
    // 与原Shelf截图同一宽度规则；原100px case只有Toolbar为100，Shelf明确为200。
    let actual_width = original_case_width.max(200.0);
    let catalog = tools();
    let mut shelf = CommandShelf::default();
    shelf.set_items(catalog.clone());
    shelf.set_context("Sidebar · 同一个原Toolbar正文");
    shelf.set_bounds(Rect::new(24.0, 24.0, actual_width, 520.0));
    shelf.update_transform(&Transform2D::identity());
    let mut runtime = UiRuntime::new(shelf);
    let prefix = format!("tool-shelf-header-{name}-actual-{}", actual_width as u32);
    let normal = frame(&mut runtime, ctx, device, queue);
    save(output, &format!("{prefix}-normal.png"), ctx, &normal);
    let (original, bounds, expanded) = observe(&mut runtime);
    assert!(expanded);
    assert!(original.draft.is_empty() && !original.preedit);
    let target = point(bounds);
    dispatch(&mut runtime, UiEvent::pointer_move(target));
    let hover = frame(&mut runtime, ctx, device, queue);
    save(output, &format!("{prefix}-hover.png"), ctx, &hover);
    assert_ne!(normal, hover, "原组头hover必须有真实GPU像素反馈");
    assert_original(&mut runtime, &original, true);
    dispatch(&mut runtime, UiEvent::pointer_down(target));
    let pressed = frame(&mut runtime, ctx, device, queue);
    save(output, &format!("{prefix}-pressed.png"), ctx, &pressed);
    assert_ne!(hover, pressed, "原组头pressed必须有真实GPU像素反馈");
    assert_eq!(runtime.focused(), Some(original.toolbar));
    assert_original(&mut runtime, &original, true);
    dispatch(&mut runtime, UiEvent::Window(WindowEvent::Unfocused));
    let cancelled = frame(&mut runtime, ctx, device, queue);
    save(output, &format!("{prefix}-cancelled.png"), ctx, &cancelled);
    assert_ne!(pressed, cancelled, "失焦必须撤销原pressed/hover反馈");
    assert_original(&mut runtime, &original, true);
    for event in [UiEvent::pointer_up(target), UiEvent::pointer_click(target)] {
        dispatch(&mut runtime, event);
        assert_original(&mut runtime, &original, true);
    }
    let tail = frame(&mut runtime, ctx, device, queue);
    save(output, &format!("{prefix}-cancelled-tail.png"), ctx, &tail);
    assert_eq!(cancelled, tail, "取消后完整尾Up/Click不能改变展开或像素");
    let fresh = point(observe(&mut runtime).1);
    for (event, expanded) in [
        (UiEvent::pointer_down(fresh), true),
        (UiEvent::pointer_up(fresh), false),
        (UiEvent::pointer_click(fresh), false),
    ] {
        dispatch(&mut runtime, event);
        assert_original(&mut runtime, &original, expanded);
    }
    assert_original(&mut runtime, &original, false);
    let collapsed = frame(&mut runtime, ctx, device, queue);
    save(output, &format!("{prefix}-collapsed.png"), ctx, &collapsed);
    assert_ne!(tail, collapsed, "freshDown必须仍能恰好折叠一次");
    assert_original(&mut runtime, &original, false);
    assert_eq!(
        runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<CommandShelf>()
            .unwrap()
            .items(),
        catalog.as_slice(),
        "所有帧必须保持原工具目录"
    );
    let record = serde_json::json!({
        "case":name,"scale":ctx.scale_factor,"original_toolbar_case_width":original_case_width,
        "actual_shelf_width":actual_width,"logical_window":[ctx.width,ctx.height],
        "physical_capture":[(ctx.width as f32*ctx.scale_factor) as u32,(ctx.height as f32*ctx.scale_factor) as u32],
        "header_key":HEADER,"header_world_rect":[bounds.x,bounds.y,bounds.width,bounds.height],
        "search_id":original.search.to_string(),"toolbar_id":original.toolbar.to_string(),
        "images":["normal","hover","pressed","cancelled","cancelled-tail","collapsed"],
        "normal_hover_differ":normal!=hover,"hover_pressed_differ":hover!=pressed,
        "pressed_cancelled_differ":pressed!=cancelled,"cancelled_tail_equal":cancelled==tail,
        "fresh_collapsed_differ":tail!=collapsed,"same_original_input_draft_selection_history":true,
        "catalog_unchanged":true,"no_tool_domain_or_clipboard_action":true,
        "scope":"原Runtime实际组头+生产UI管线/字体GPU像素；不等于物理输入或完整工作台视觉验收"
    });
    std::fs::write(
        Path::new(output).join(format!("{prefix}.json")),
        serde_json::to_vec_pretty(&record).unwrap(),
    )
    .unwrap();
}
