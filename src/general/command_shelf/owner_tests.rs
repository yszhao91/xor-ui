//! 原搜索与标题所有者的真实Runtime合同，不伪造pressed/focus或清命令队列。
use super::*;
use crate::{KeyCode, KeyboardEvent, KeyboardEventType, PointerButton, PointerPhase, TextEvent};
use crate::{Theme, ToolbarGroupStyle as S, Transform2D, UiRuntime, WindowEvent};

fn shelf(runtime: &mut UiRuntime) -> &mut CommandShelf {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn fixture() -> UiRuntime {
    let mut value = CommandShelf::default();
    value.set_items(
        (0..12)
            .map(|index| {
                let (group, title, style) = if index < 10 {
                    ("first", "第一组", S::IconsOnly)
                } else {
                    ("second", "第二组", S::IconAndText)
                };
                CommandPaletteItem::new(format!("tool/{index}"), format!("工具{index}"))
                    .icon(crate::SemanticIcon::Line)
                    .tool_group(group, title, style)
            })
            .collect(),
    );
    value.set_bounds(Rect::new(20., 30., 200., 600.));
    value.update_transform(&Transform2D::identity());
    let mut runtime = UiRuntime::new(value);
    runtime.render(&mut UIRenderContext::new_headless(600, 700, Theme::light()));
    runtime
}
fn world(value: &CommandShelf, rect: Rect) -> Point {
    let rect = value.transform.local_rect_to_world(rect);
    Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5)
}
fn click(runtime: &mut UiRuntime, point: Point) {
    for event in [
        UiEvent::pointer_down(point),
        UiEvent::pointer_up(point),
        UiEvent::pointer_click(point),
    ] {
        runtime.dispatch_event(&event);
    }
}
#[test]
fn shelf_owner_search_repeat_does_not_invoke_a_second_command_or_change_original_draft() {
    let mut runtime = fixture();
    let point = {
        let s = shelf(&mut runtime);
        world(s, s.search_rect())
    };
    click(&mut runtime, point);
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("tool/0")));
    let id = shelf(&mut runtime).search.id();
    assert_eq!(runtime.focused(), Some(id));
    assert_eq!(shelf(&mut runtime).matching_indices(), [0]);
    let original = shelf(&mut runtime).search.value().to_owned();
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert_eq!(
        shelf(&mut runtime).take_invoked_action().as_deref(),
        Some("tool/0")
    );
    let mut repeat = KeyboardEvent::new(KeyCode::Enter, KeyboardEventType::Down);
    repeat.repeat = true;
    runtime.dispatch_event(&UiEvent::Keyboard(repeat));
    assert!(
        shelf(&mut runtime).take_invoked_action().is_none(),
        "长按搜索确认不能再导出原工具命令"
    );
    assert_eq!(runtime.focused(), Some(id));
    assert_eq!(shelf(&mut runtime).search.value(), original);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert_eq!(
        shelf(&mut runtime).take_invoked_action().as_deref(),
        Some("tool/0")
    );
}

#[test]
fn shelf_owner_header_reflow_or_cancel_does_not_transfer_tail_click_to_a_button() {
    // 首项是真实样式重排目标；后续取消边界只在首项通过后才计抵达。
    for cancel in ["reflow", "unfocused", "escape", "leave"] {
        let mut runtime = fixture();
        let (point, toolbar_id, search_id) = {
            let s = shelf(&mut runtime);
            let layout = s.shelf_layout();
            let rect = layout
                .groups
                .iter()
                .find(|(id, _, _)| id == "second")
                .unwrap()
                .2;
            (
                world(s, s.displayed_rect(rect, &layout)),
                s.content.borrow().toolbar.focus_id(),
                s.search.id(),
            )
        };
        runtime.dispatch_event(&UiEvent::pointer_down(point));
        assert_eq!(
            shelf(&mut runtime).content.borrow().toolbar.focused_key(),
            Some("toolbar/group/second")
        );
        assert!(
            shelf(&mut runtime)
                .content
                .borrow()
                .toolbar
                .owns_pointer_release(&UiEvent::pointer_up(point))
        );
        assert!(shelf(&mut runtime).set_group_style("first", S::IconAndText));
        runtime.synchronize();
        runtime.render(&mut UIRenderContext::new_headless(600, 700, Theme::light()));
        let target = {
            let s = shelf(&mut runtime);
            let (x, y) = s.transform.world_to_local(point.x, point.y).unwrap();
            match s.hit_at(Point::new(x, y), &s.shelf_layout()) {
                Some(geometry::Hit::Command(key)) => key,
                other => panic!("真实原几何须已把旧标题点重排成按钮：{other:?}"),
            }
        };
        match cancel {
            "unfocused" => {
                runtime.dispatch_event(&UiEvent::Window(WindowEvent::Unfocused));
            }
            "escape" => {
                runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
            }
            "leave" => {
                runtime.dispatch_event(&UiEvent::pointer(
                    point,
                    PointerButton::Left,
                    PointerPhase::Leave,
                ));
            }
            _ => {}
        }
        for event in [UiEvent::pointer_up(point), UiEvent::pointer_click(point)] {
            runtime.dispatch_event(&event);
            assert!(
                shelf(&mut runtime).take_invoked_action().is_none(),
                "旧标题{cancel}手势不能执行新按钮{target}"
            );
        }
        let s = shelf(&mut runtime);
        assert!(s.collapsed.is_empty(), "旧标题手势不能顺便折叠新组");
        assert_eq!(s.search.id(), search_id);
        assert!(s.search.value().is_empty());
        assert_eq!(s.content.borrow().toolbar.focus_id(), toolbar_id);
        click(&mut runtime, point);
        assert_eq!(
            shelf(&mut runtime).take_invoked_action().as_deref(),
            Some(target.as_str()),
            "freshDown原新按钮仍可单次执行"
        );
    }
}
#[test]
fn shelf_owner_header_native_down_click_does_not_invoke_reflowed_button() {
    let mut runtime = fixture();
    let point = {
        let s = shelf(&mut runtime);
        let layout = s.shelf_layout();
        let rect = layout
            .groups
            .iter()
            .find(|(id, _, _)| id == "second")
            .unwrap()
            .2;
        world(s, s.displayed_rect(rect, &layout))
    };
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    assert!(shelf(&mut runtime).set_group_style("first", S::IconAndText));
    runtime.synchronize();
    runtime.render(&mut UIRenderContext::new_headless(600, 700, Theme::light()));
    let target = {
        let s = shelf(&mut runtime);
        let (x, y) = s.transform.world_to_local(point.x, point.y).unwrap();
        match s.hit_at(Point::new(x, y), &s.shelf_layout()) {
            Some(geometry::Hit::Command(key)) => key,
            other => panic!("真实旧标题点须变成按钮：{other:?}"),
        }
    };
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert!(shelf(&mut runtime).take_invoked_action().is_none());
    click(&mut runtime, point);
    assert_eq!(
        shelf(&mut runtime).take_invoked_action().as_deref(),
        Some(target.as_str())
    );
}

#[test]
fn shelf_owner_body_reflow_tail_does_not_collapse_a_different_header() {
    let mut runtime = fixture();
    assert!(shelf(&mut runtime).set_group_style("first", S::IconAndText));
    runtime.synchronize();
    runtime.render(&mut UIRenderContext::new_headless(600, 700, Theme::light()));
    let point = {
        let s = shelf(&mut runtime);
        let layout = s.shelf_layout();
        let rect = layout
            .items
            .iter()
            .find(|(index, _)| s.items[*index].action_id == "tool/2")
            .unwrap()
            .1;
        let rect = s
            .transform
            .local_rect_to_world(s.displayed_rect(rect, &layout));
        Point::new(rect.x + 5.0, rect.y + 5.0)
    };
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    let toolbar_id = shelf(&mut runtime).content.borrow().toolbar.focus_id();
    assert_eq!(runtime.focused(), Some(toolbar_id));
    assert_eq!(
        shelf(&mut runtime).content.borrow().toolbar.focused_key(),
        Some("tool/2")
    );
    assert!(shelf(&mut runtime).set_group_style("first", S::IconsOnly));
    runtime.synchronize();
    runtime.render(&mut UIRenderContext::new_headless(600, 700, Theme::light()));
    {
        let s = shelf(&mut runtime);
        let (x, y) = s.transform.world_to_local(point.x, point.y).unwrap();
        assert_eq!(
            s.hit_at(Point::new(x, y), &s.shelf_layout()),
            Some(geometry::Hit::Group("second".into())),
            "真实旧按钮点必须已变成另一个组标题"
        );
    }
    for event in [UiEvent::pointer_up(point), UiEvent::pointer_click(point)] {
        runtime.dispatch_event(&event);
        assert!(shelf(&mut runtime).take_invoked_action().is_none());
        assert!(
            shelf(&mut runtime).collapsed.is_empty(),
            "旧正文按钮手势不能把尾Click交给新位置上的组标题"
        );
    }
    click(&mut runtime, point);
    assert!(
        shelf(&mut runtime).collapsed.contains("second"),
        "新一轮真实Down/Up/Click仍应正常折叠原组"
    );
}
