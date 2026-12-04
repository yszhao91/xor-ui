//! 每个容器窄/正常和浅/深各一例；DPI按贴边与窄组风险分配，不全排列。
use crate::editor::workbench::workspace::view_regions::ViewRegion;
#[derive(Clone, Copy, Debug)]
pub(super) struct Case {
    pub id: &'static str,
    pub region: ViewRegion,
    pub width: f32,
    pub dark: bool,
    pub scale: f32,
    pub states_anchor: bool,
}
pub(super) fn cases() -> [Case; 12] {
    use ViewRegion::{Editor, PrimarySidebar as Left, SecondarySidebar as Right};
    [
        case("center-normal-light-100", Editor, 640., false, 1., true),
        case("center-normal-dark-150", Editor, 640., true, 1.5, false),
        case("center-narrow-light-200", Editor, 180., false, 2., false),
        case("center-narrow-dark-125", Editor, 180., true, 1.25, false),
        case("left-normal-light-150", Left, 320., false, 1.5, false),
        case("left-normal-dark-100", Left, 320., true, 1., false),
        case("left-narrow-light-125", Left, 140., false, 1.25, false),
        case("left-narrow-dark-200", Left, 140., true, 2., true),
        case("right-normal-light-125", Right, 320., false, 1.25, false),
        case("right-normal-dark-200", Right, 320., true, 2., false),
        case("right-narrow-light-200", Right, 140., false, 2., false),
        case("right-narrow-dark-150", Right, 140., true, 1.5, false),
    ]
}
fn case(
    id: &'static str,
    region: ViewRegion,
    width: f32,
    dark: bool,
    scale: f32,
    states_anchor: bool,
) -> Case {
    Case {
        id,
        region,
        width,
        dark,
        scale,
        states_anchor,
    }
}
