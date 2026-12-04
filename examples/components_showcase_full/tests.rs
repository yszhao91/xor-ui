//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use xor_ui::core::component::{
    Component, ComponentContainer, ComponentTransform, EventPropagation,
};
use xor_ui::core::transform::Transform2D;
use xor_ui::core::{LayoutProps, Rect};
use xor_ui::impl_component_layout_props;

const PROBE_FILL: [f32; 4] = [0.9, 0.2, 0.4, 1.0];

struct ProbeBox {
    transform: ComponentTransform,
    layout_props: LayoutProps,
    size: (f32, f32),
}

impl ProbeBox {
    fn new(width: f32, height: f32) -> Self {
        Self {
            transform: ComponentTransform::new(),
            layout_props: LayoutProps::default(),
            size: (width, height),
        }
    }
}

impl Component for ProbeBox {
    impl_component_layout_props!();

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        ctx.fill_rounded_rect(
            Rect::new(0.0, 0.0, self.size.0, self.size.1),
            self.size.0,
            self.size.1,
            0.0,
            PROBE_FILL,
        );
    }

    fn handle_event(
        &mut self,
        _ctx: &mut xor_ui::core::EventCtx,
        _event: &UiEvent,
    ) -> EventPropagation {
        EventPropagation::Continue
    }
}

#[test]
fn editor_is_default_and_first_showcase_tab() {
    let app = AppState::new();
    let tabs = AppState::main_tab_items();

    assert_eq!(app.active_tab, DEFAULT_TAB_KEY);
    assert_eq!(
        tabs.first().map(|tab| tab.key.as_str()),
        Some(DEFAULT_TAB_KEY)
    );
}

#[test]
fn main_navigation_switches_the_runtime_page_from_one_pointer_click() {
    let mut app = AppState::new();
    let root = app.build_root_container(1200.0, 800.0);
    app.runtime = Some(UiRuntime::new(root));

    // 固定标签尺寸隔离字体差异，保留完整导航及溢出控件，验证同一UiRuntime的一次点击分派。
    let container = app
        .runtime
        .as_mut()
        .expect("runtime")
        .root_mut()
        .as_any_mut()
        .downcast_mut::<xor_ui::layout::container::Container>()
        .expect("root container");
    let tabs = container.children_mut()[0]
        .as_any_mut()
        .downcast_mut::<Tabs>()
        .expect("main tabs");
    tabs.config.min_tab_width = Some(80.0);
    tabs.config.max_tab_width = Some(80.0);
    tabs.config.tab_bar_gutter = Some(0.0);

    let mut ctx = UIRenderContext::new_headless(1200, 800, Theme::light());
    app.runtime.as_mut().expect("runtime").render(&mut ctx);

    assert_eq!(AppState::main_tab_items()[1].key, "button");
    app.dispatch_ui_event(UiEvent::pointer_click(xor_ui::core::Point::new(
        168.0, 25.0,
    )));
    app.check_and_update_active_tab();

    assert_eq!(app.active_tab, "button");
}

#[test]
fn editor_workbench_stays_inside_scroll_viewport_and_starts_first_screen() {
    let mut app = AppState::new();
    let mut root = app.build_root_container(420.0, 960.0);
    root.transform_mut().set_position(0.0, 0.0);
    root.transform_mut()
        .update_world_transform(&Transform2D::identity());

    let theme = editor_theme();
    let workbench_background = theme.colors.bg_layout;
    let mut ctx = UIRenderContext::new_headless(420, 960, theme);
    root.render(&mut ctx);

    let workbench_rect = ctx
        .shape_renderer
        .debug_fill_rects()
        .iter()
        // Tabs 分隔线与工作区共用颜色Token，查询时排除线条。
        .find(|entry| entry.color == workbench_background && entry.rect.height > 1.0)
        .map(|entry| entry.rect)
        .expect("editor workbench background should render");

    assert!(workbench_rect.x >= 0.0, "workbench starts offscreen");
    assert!(
        workbench_rect.x + workbench_rect.width <= 420.0,
        "workbench overflows viewport: {:?}",
        workbench_rect
    );
    assert_close(
        "editor workbench starts directly below tab bar",
        workbench_rect.y,
        TAB_BAR_HEIGHT,
    );
}

#[test]
fn navigation_exposes_every_default_stable_component_family() {
    let keys = AppState::main_tab_items()
        .into_iter()
        .map(|tab| tab.key)
        .collect::<std::collections::HashSet<_>>();

    for required in [
        "editor",
        "button",
        "input",
        "checkbox",
        "radio",
        "switch",
        "slider",
        "select",
        "menu",
        "dropdown",
        "tabs",
        "tooltip",
        "popover",
        "modal",
        "drawer",
        "layout",
        "scrollview",
        "list",
        "tree",
        "table",
        "dock",
        "canvas",
        "text",
        "icon",
        "style",
    ] {
        assert!(
            keys.contains(required),
            "missing stable showcase tab {required}"
        );
    }
}

#[path = "tests/layout.rs"]
mod layout;
use layout::assert_close;
#[path = "tests/rendering.rs"]
mod rendering;
