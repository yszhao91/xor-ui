//! Canvas 滚轮单位归一化。

use crate::core::{Point, WheelType};

/// 浏览器与桌面 UI 普遍采用约 40 逻辑像素对应一格滚轮的基准。
const PIXELS_PER_LINE: f32 = 40.0;
const LINES_PER_PAGE: f32 = 12.0;

/// 将离散滚轮格和触控板像素增量统一成连续的“行”单位。
///
/// Canvas 下游只消费设备无关的逻辑增量，避免高分辨率触控板的像素值被
/// 当成滚轮格数后造成相机瞬间缩放到极限。
pub(super) fn normalized_wheel_delta(delta_x: f32, delta_y: f32, wheel_type: WheelType) -> Point {
    let scale = match wheel_type {
        WheelType::Line => 1.0,
        WheelType::Pixel => PIXELS_PER_LINE.recip(),
        WheelType::Page => LINES_PER_PAGE,
    };
    Point::new(delta_x * scale, delta_y * scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixel_and_line_wheel_deltas_share_one_logical_scale() {
        let line = normalized_wheel_delta(0.0, 4.0, WheelType::Line);
        let pixel = normalized_wheel_delta(0.0, 160.0, WheelType::Pixel);

        assert_eq!(line, pixel);
    }
}
