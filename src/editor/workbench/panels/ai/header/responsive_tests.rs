//! 原Chat控件的真实Runtime、原几何矩阵和显式GPU回读合同。
use super::*;
mod fixture;
#[path = "responsive_tests/geometry.rs"]
mod layout_contracts;
mod original_regressions;
mod pixels;
mod qualification;
mod visual;

mod representative;

mod tooltip_edges;

mod footer_hint;
