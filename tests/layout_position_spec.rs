use std::cell::Cell;
use std::rc::Rc;
use xor_ui::{
    Affix, Alignment, Component, ComponentContainer as ContainerTrait, ComponentTransform,
    Dimension, Divider, EventPropagation, FlexBox, FlexDirection, Grid, JustifyContent,
    LayoutContainer as Container, LayoutDirection, LayoutProps, Padding, Point, Rect,
    ScrollDirection, ScrollView, ScrollViewConfig, Size, Space, SpaceAlign, SpaceDirection, Theme,
    Transform2D, UIRenderContext, UiEvent, impl_component_layout_props,
};

const EPSILON: f32 = 0.001;
const TEST_FILL: [f32; 4] = [0.25, 0.5, 0.75, 1.0];

#[path = "layout_position_spec/fixtures.rs"]
mod fixtures;
use fixtures::EventProbe;
use fixtures::ResizableBox;
use fixtures::assert_close;
use fixtures::assert_rects_close;
use fixtures::assert_rendered_rects_close;
use fixtures::fixed;
use fixtures::fixed_with_props;
use fixtures::rendered_test_rects;
#[path = "layout_position_spec/containers.rs"]
mod containers;
#[path = "layout_position_spec/flexbox.rs"]
mod flexbox;
#[path = "layout_position_spec/measurement.rs"]
mod measurement;
#[path = "layout_position_spec/scrolling.rs"]
mod scrolling;
#[path = "layout_position_spec/spacing.rs"]
mod spacing;
