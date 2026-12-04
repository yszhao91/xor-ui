use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::interaction::PointerPhase;
use crate::core::layout_props::LayoutProps;
use crate::core::style_props::StyleProps;
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::{Point, Rect, UIRenderContext, UiEvent};
use crate::general::{StyledSurface, StyledText};
use crate::impl_component_layout_props;

#[derive(Debug, Clone)]
pub struct ActionSegment {
    pub key: String,
    pub label: String,
    pub active: bool,
    pub disabled: bool,
    pub style: StyleProps,
    pub active_style: StyleProps,
    pub hover_style: StyleProps,
    pub pressed_style: StyleProps,
    pub disabled_style: StyleProps,
}

impl ActionSegment {
    pub fn new(key: impl Into<String>, label: impl Into<String>, width: f32) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            active: false,
            disabled: false,
            style: StyleProps::new().width(width),
            active_style: StyleProps::new(),
            hover_style: StyleProps::new(),
            pressed_style: StyleProps::new(),
            disabled_style: StyleProps::new(),
        }
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.style = self.style.width(width);
        self
    }

    pub fn style(mut self, style: StyleProps) -> Self {
        self.style = self.style.merge(style);
        self
    }

    pub fn active_style(mut self, style: StyleProps) -> Self {
        self.active_style = self.active_style.merge(style);
        self
    }

    pub fn hover_style(mut self, style: StyleProps) -> Self {
        self.hover_style = self.hover_style.merge(style);
        self
    }

    pub fn pressed_style(mut self, style: StyleProps) -> Self {
        self.pressed_style = self.pressed_style.merge(style);
        self
    }

    pub fn disabled_style(mut self, style: StyleProps) -> Self {
        self.disabled_style = self.disabled_style.merge(style);
        self
    }

    fn resolved_width(&self) -> f32 {
        self.style.width.unwrap_or(0.0).max(0.0)
    }
}

#[derive(Debug, Clone)]
pub struct ActionSegmentGroup {
    pub segments: Vec<ActionSegment>,
    pub transform: ComponentTransform,
    pub layout_props: LayoutProps,
    pub size: (f32, f32),
    pub gap: f32,
    pub style: StyleProps,
    pub active_style: StyleProps,
    pub hover_style: StyleProps,
    pub pressed_style: StyleProps,
    pub disabled_style: StyleProps,
    hovered_key: Option<String>,
    pressed_key: Option<String>,
    clicked_key: Option<String>,
}

impl ActionSegmentGroup {
    pub fn new(segments: Vec<ActionSegment>) -> Self {
        let width = Self::measure_width(&segments, 0.0);
        Self {
            segments,
            transform: ComponentTransform::new(),
            layout_props: LayoutProps::default(),
            size: (width, 30.0),
            gap: 0.0,
            style: StyleProps::new(),
            active_style: StyleProps::new(),
            hover_style: StyleProps::new(),
            pressed_style: StyleProps::new(),
            disabled_style: StyleProps::new(),
            hovered_key: None,
            pressed_key: None,
            clicked_key: None,
        }
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.transform.set_position(x, y);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.size.1 = height;
        self.style = self.style.height(height);
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self.size.0 = Self::measure_width(&self.segments, self.gap);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.size.0 = width;
        self.style = self.style.width(width);
        self
    }

    pub fn style(mut self, style: StyleProps) -> Self {
        if let Some(width) = style.width {
            self.size.0 = width;
        }
        if let Some(height) = style.height {
            self.size.1 = height;
        }
        self.style = self.style.merge(style);
        self
    }

    pub fn active_style(mut self, style: StyleProps) -> Self {
        self.active_style = self.active_style.merge(style);
        self
    }

    pub fn hover_style(mut self, style: StyleProps) -> Self {
        self.hover_style = self.hover_style.merge(style);
        self
    }

    pub fn pressed_style(mut self, style: StyleProps) -> Self {
        self.pressed_style = self.pressed_style.merge(style);
        self
    }

    pub fn disabled_style(mut self, style: StyleProps) -> Self {
        self.disabled_style = self.disabled_style.merge(style);
        self
    }

    pub fn clicked_key(&self) -> Option<&str> {
        self.clicked_key.as_deref()
    }

    pub fn take_clicked_key(&mut self) -> Option<String> {
        self.clicked_key.take()
    }

    pub fn set_active(&mut self, key: &str, active: bool) {
        if let Some(segment) = self.segments.iter_mut().find(|segment| segment.key == key) {
            segment.active = active;
        }
    }

    fn measure_width(segments: &[ActionSegment], gap: f32) -> f32 {
        let segment_width: f32 = segments.iter().map(ActionSegment::resolved_width).sum();
        let gap_width = gap * segments.len().saturating_sub(1) as f32;
        segment_width + gap_width
    }

    fn local_segment_rects(&self) -> Vec<(usize, Rect)> {
        let mut x = 0.0;
        self.segments
            .iter()
            .enumerate()
            .map(|(index, segment)| {
                let width = segment.resolved_width();
                let rect = Rect::new(x, 0.0, width, self.size.1);
                x += width + self.gap;
                (index, rect)
            })
            .collect()
    }

    fn segment_key_at_local_point(&self, point: Point) -> Option<String> {
        self.local_segment_rects()
            .into_iter()
            .find(|(index, rect)| {
                rect.contains(point) && !self.segments.get(*index).is_some_and(|s| s.disabled)
            })
            .and_then(|(index, _)| self.segments.get(index).map(|segment| segment.key.clone()))
    }

    fn segment_key_at_event_point(&self, event: &UiEvent) -> Option<String> {
        self.transform
            .event_point_to_local(event)
            .and_then(|local| self.segment_key_at_local_point(local))
    }
}

#[cfg(test)]
mod tests;

#[path = "action_segment_group/component_contract.rs"]
mod component_contract;
