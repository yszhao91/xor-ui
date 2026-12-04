use std::sync::{Arc, Mutex};

use crate::core::{
    Component, ComponentTransform, EventCtx, EventPropagation, LayoutProps, Point, Rect,
    UIRenderContext, UiEvent,
};
use crate::layout::{PositionConfig, container::Container};

struct LayerProbe {
    name: &'static str,
    transform: ComponentTransform,
    layout: LayoutProps,
    log: Arc<Mutex<Vec<&'static str>>>,
}

struct HoverProbe {
    transform: ComponentTransform,
    layout: LayoutProps,
    hovered: Arc<Mutex<bool>>,
}

impl HoverProbe {
    fn new(z_index: i32, hovered: Arc<Mutex<bool>>) -> Self {
        Self {
            transform: ComponentTransform::default(),
            layout: LayoutProps::new().position(PositionConfig::absolute().z_index(z_index)),
            hovered,
        }
    }
}

impl Component for HoverProbe {
    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn layout_props(&self) -> &LayoutProps {
        &self.layout
    }

    fn layout_props_mut(&mut self) -> &mut LayoutProps {
        &mut self.layout
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, 80.0, 40.0)
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn render_content(&mut self, _ctx: &mut UIRenderContext) {}

    fn clear_hover_state(&mut self, _ctx: &mut EventCtx) {
        *self.hovered.lock().expect("hover state poisoned") = false;
    }

    fn handle_event(&mut self, _ctx: &mut EventCtx, event: &UiEvent) -> EventPropagation {
        let inside = event
            .pointer_position()
            .is_some_and(|point| self.hit_test(point.x, point.y));
        *self.hovered.lock().expect("hover state poisoned") = inside;
        if inside {
            EventPropagation::Stop
        } else {
            EventPropagation::Continue
        }
    }
}

impl LayerProbe {
    fn new(name: &'static str, z_index: i32, log: Arc<Mutex<Vec<&'static str>>>) -> Self {
        Self {
            name,
            transform: ComponentTransform::default(),
            layout: LayoutProps::new().position(PositionConfig::absolute().z_index(z_index)),
            log,
        }
    }
}

impl Component for LayerProbe {
    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn layout_props(&self) -> &LayoutProps {
        &self.layout
    }

    fn layout_props_mut(&mut self) -> &mut LayoutProps {
        &mut self.layout
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, 80.0, 40.0)
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn render_content(&mut self, _ctx: &mut UIRenderContext) {}

    fn handle_event(&mut self, _ctx: &mut EventCtx, _event: &UiEvent) -> EventPropagation {
        self.log.lock().expect("layer log poisoned").push(self.name);
        EventPropagation::Stop
    }
}

#[test]
fn z_index_defines_the_same_topmost_event_order_as_rendering() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut container = Container::new(160.0, 100.0);
    container.add_child(Box::new(LayerProbe::new("base", 0, Arc::clone(&log))));
    container.add_child(Box::new(LayerProbe::new("popup", 100, Arc::clone(&log))));

    let propagation = container.handle_event(
        &mut EventCtx::default(),
        &UiEvent::pointer_down(Point::new(10.0, 10.0)),
    );

    assert_eq!(propagation, EventPropagation::Stop);
    assert_eq!(*log.lock().expect("layer log poisoned"), vec!["popup"]);
}

#[test]
fn equal_z_index_keeps_later_declaration_on_top() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut container = Container::new(160.0, 100.0);
    container.add_child(Box::new(LayerProbe::new("first", 5, Arc::clone(&log))));
    container.add_child(Box::new(LayerProbe::new("second", 5, Arc::clone(&log))));

    container.handle_event(
        &mut EventCtx::default(),
        &UiEvent::pointer_click(Point::new(10.0, 10.0)),
    );

    assert_eq!(*log.lock().expect("layer log poisoned"), vec!["second"]);
}

#[test]
fn pointer_move_clears_hover_from_occluded_lower_z_siblings() {
    let lower_hover = Arc::new(Mutex::new(true));
    let upper_hover = Arc::new(Mutex::new(false));
    let mut container = Container::new(160.0, 100.0).with_spacing(-40.0);
    container.add_child(Box::new(HoverProbe::new(0, Arc::clone(&lower_hover))));
    container.add_child(Box::new(HoverProbe::new(100, Arc::clone(&upper_hover))));

    assert_eq!(
        container.handle_event(
            &mut EventCtx::default(),
            &UiEvent::pointer_move(Point::new(10.0, 10.0)),
        ),
        EventPropagation::Stop
    );
    assert!(*upper_hover.lock().expect("upper hover poisoned"));
    assert!(
        !*lower_hover.lock().expect("lower hover poisoned"),
        "被更高 z-index 控件遮挡的旧 hover 必须立即清除"
    );
}

#[test]
fn pointer_move_no_hit_clears_hover_on_all_siblings() {
    let lower_hover = Arc::new(Mutex::new(true));
    let upper_hover = Arc::new(Mutex::new(true));
    let mut container = Container::new(160.0, 100.0);
    container.add_child(Box::new(HoverProbe::new(0, Arc::clone(&lower_hover))));
    container.add_child(Box::new(HoverProbe::new(100, Arc::clone(&upper_hover))));

    assert_eq!(
        container.handle_event(
            &mut EventCtx::default(),
            &UiEvent::pointer_move(Point::new(200.0, 200.0)),
        ),
        EventPropagation::Continue
    );
    assert!(
        !*lower_hover.lock().expect("lower hover poisoned"),
        "移出所有命中区域后应清理下层 hover"
    );
    assert!(
        !*upper_hover.lock().expect("upper hover poisoned"),
        "移出所有命中区域后应清理上层 hover"
    );
}
