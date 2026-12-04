//! Layout debug helpers.

use crate::core::{Point, Rect, TextAlign, TextBaseline, UIRenderContext};
use std::sync::atomic::{AtomicBool, Ordering};

static DEBUG_MODE: AtomicBool = AtomicBool::new(false);

pub fn enable_debug_mode() {
    DEBUG_MODE.store(true, Ordering::Relaxed);
    println!("layout debug mode enabled");
}

pub fn disable_debug_mode() {
    DEBUG_MODE.store(false, Ordering::Relaxed);
    println!("layout debug mode disabled");
}

pub fn is_debug_mode() -> bool {
    DEBUG_MODE.load(Ordering::Relaxed)
}

#[derive(Debug, Clone)]
pub struct DebugInfo {
    pub name: String,
    pub local_bounds: Rect,
    pub world_bounds: Rect,
    pub expected_size: (f32, f32),
    pub actual_size: (f32, f32),
    pub children_count: usize,
}

impl UIRenderContext {
    pub fn debug_draw_bounds(&mut self, info: &DebugInfo) {
        if !is_debug_mode() {
            return;
        }

        let size_match = (info.expected_size.0 - info.actual_size.0).abs() <= 1.0
            && (info.expected_size.1 - info.actual_size.1).abs() <= 1.0;

        if !size_match {
            println!(
                "warn {} @ ({:.0},{:.0}): actual={}x{} expected={}x{} children={}",
                info.name,
                info.world_bounds.x,
                info.world_bounds.y,
                info.actual_size.0 as i32,
                info.actual_size.1 as i32,
                info.expected_size.0 as i32,
                info.expected_size.1 as i32,
                info.children_count
            );
        } else {
            println!(
                "ok {} @ ({:.0},{:.0}): {}x{} children={}",
                info.name,
                info.world_bounds.x,
                info.world_bounds.y,
                info.actual_size.0 as i32,
                info.actual_size.1 as i32,
                info.children_count
            );
        }

        let bounds = info.world_bounds;
        self.stroke_rounded_rect(bounds, 0.0, 2.0, [1.0, 0.0, 0.0, 0.8], None);

        let text = format!(
            "{}: {}x{} (expected: {}x{})",
            info.name,
            info.actual_size.0 as i32,
            info.actual_size.1 as i32,
            info.expected_size.0 as i32,
            info.expected_size.1 as i32
        );
        let text_x = bounds.x + 2.0;
        let text_y = bounds.y - 18.0;
        let text_bg_width = text.len() as f32 * 7.0 + 8.0;
        let text_bg_height = 16.0;

        self.fill_rounded_rect(
            Rect::new(text_x, text_y, text_bg_width, text_bg_height),
            text_bg_width,
            text_bg_height,
            0.0,
            [0.0, 0.0, 0.0, 0.7],
        );
        self.draw_text(
            &text,
            Point::new(text_x + 4.0, text_y + 2.0),
            TextAlign::Left,
            TextBaseline::Top,
            [1.0, 1.0, 1.0, 1.0],
            12.0,
        );

        if !size_match {
            let warning = Rect::new(
                bounds.x - 2.0,
                bounds.y - 2.0,
                bounds.width + 4.0,
                bounds.height + 4.0,
            );
            self.stroke_rounded_rect(warning, 0.0, 3.0, [1.0, 1.0, 0.0, 1.0], None);
        }
    }

    pub fn debug_draw_grid(&mut self, grid_size: f32) {
        if !is_debug_mode() || grid_size <= 0.0 {
            return;
        }

        let width = self.width as f32;
        let height = self.height as f32;
        let color = [0.5, 0.5, 0.5, 0.2];

        let mut x = 0.0;
        while x <= width {
            self.draw_line(Point::new(x, 0.0), Point::new(x, height), 1.0, color);
            x += grid_size;
        }

        let mut y = 0.0;
        while y <= height {
            self.draw_line(Point::new(0.0, y), Point::new(width, y), 1.0, color);
            y += grid_size;
        }
    }
}
