//! 真实 Input 获焦后第一次点击滑块必须保留文本焦点并完成拖动。
use super::*;
use crate::core::{ComponentId, WindowEvent};
use crate::{Input, InputConfig};

fn focused_parent(kind: usize) -> (Box<dyn Component>, ComponentId) {
    let mut input = Input::new(InputConfig::default()).size(180.0, 32.0);
    input.layout_props_mut().flex_shrink = 0.0;
    let id = input.id();
    let input: Box<dyn Component> = Box::new(input);
    let mut body = row(Rc::new(Cell::new(400.0)), Rc::new(Cell::new(0)));
    let parent: Box<dyn Component> = match kind {
        0 => {
            let mut parent = Container::new(200.0, 100.0);
            parent.add_child(input);
            parent.add_child(body);
            Box::new(parent)
        }
        1 => {
            let mut parent = FlexBox::vertical(200.0, 100.0);
            parent.add_child(input);
            parent.add_child(body);
            Box::new(parent)
        }
        2 => Box::new(
            Grid::new(200.0, 100.0)
                .columns(1)
                .add_child(input, 1)
                .add_child(body, 1),
        ),
        3 => {
            body.transform_mut().set_position(0.0, 32.0);
            let mut parent =
                ScrollView::with_bounds(ScrollViewConfig::default(), 0.0, 0.0, 200.0, 100.0);
            parent.add_child(input);
            parent.add_child(body);
            Box::new(parent)
        }
        4 => Box::new(
            Space::new(200.0, 100.0)
                .direction(SpaceDirection::Vertical)
                .add_child(input)
                .add_child(body),
        ),
        _ => unreachable!(),
    };
    (parent, id)
}

#[test]
fn first_scrollbar_drag_preserves_real_input_focus_and_window_unfocus_cancels() {
    for kind in 0..5 {
        let (parent, input_id) = focused_parent(kind);
        let mut runtime = crate::UiRuntime::from_boxed(parent);
        runtime
            .root_mut()
            .update_transform(&Transform2D::identity());
        runtime.root_mut().layout();
        runtime.dispatch_event(&UiEvent::pointer_down(Point::new(20.0, 15.0)));
        let focused = runtime.dispatch_event(&UiEvent::pointer_up(Point::new(20.0, 15.0)));
        assert_eq!(focused.focused, Some(input_id));
        let down = runtime.dispatch_event(&UiEvent::pointer_down(Point::new(196.0, 10.0)));
        assert_eq!(down.focused, Some(input_id), "容器 {kind} 滑块抢走编辑焦点");
        assert!(
            down.pointer_capture.is_some(),
            "容器 {kind} 第一次拖动捕获被Blur撤销"
        );
        let moved = runtime.dispatch_event(&UiEvent::pointer_move(Point::new(196.0, 1000.0)));
        assert!(moved.redraw_requested);
        assert!(offset(&mut runtime, kind) >= 332.0);
        let up = runtime.dispatch_event(&UiEvent::pointer_up(Point::new(196.0, 1000.0)));
        assert!(up.pointer_capture.is_none());
        assert_eq!(up.focused, Some(input_id));
        // 轨道翻页同样保留当前文本焦点。
        let page = runtime.dispatch_event(&UiEvent::pointer_down(Point::new(196.0, 5.0)));
        assert_eq!(page.focused, Some(input_id));
        runtime.dispatch_event(&wheel(WheelType::Pixel, 10000.0));
        let captured = runtime.dispatch_event(&UiEvent::pointer_down(Point::new(196.0, 10.0)));
        assert!(captured.pointer_capture.is_some());
        let escape = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
        assert!(escape.pointer_capture.is_none());
        assert_eq!(escape.focused, Some(input_id));
        let captured = runtime.dispatch_event(&UiEvent::pointer_down(Point::new(196.0, 10.0)));
        assert!(captured.pointer_capture.is_some());
        let unfocused = runtime.dispatch_event(&UiEvent::Window(WindowEvent::Unfocused));
        assert!(unfocused.pointer_capture.is_none(), "窗口失焦必须取消拖动");
    }
}
