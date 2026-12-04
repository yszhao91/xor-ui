use super::*;
use fixture::*;
fn separated(a: Rect, b: Rect) -> bool {
    a.width <= 0.
        || b.width <= 0.
        || a.right() <= b.x
        || b.right() <= a.x
        || a.bottom() <= b.y
        || b.bottom() <= a.y
}
#[test]
fn ai_controls_v2_geometry_uses_one_nonoverlapping_layout_at_narrow_boundaries() {
    for width in [120., 140., 180., 240., 319., 320., 600., 1920.] {
        for height in [220., 250., 300., 301., 600., 900.] {
            let panel = Rect::new(31., 43., width, height);
            let composer = super::super::super::geometry::composer_rect(panel);
            let input = super::super::super::geometry::input_rect(panel);
            let agent = super::super::super::geometry::agent_rect(panel);
            let model = super::super::super::geometry::model_rect(panel);
            let send = super::super::super::geometry::send_rect(panel);
            for rect in [input, agent, send] {
                assert!(
                    rect.width > 0. && rect.height > 0.,
                    "{width}x{height}: {rect:?}"
                );
                assert!(rect.x >= composer.x && rect.right() <= composer.right() + 0.01);
                assert!(rect.y >= composer.y && rect.bottom() <= composer.bottom() + 0.01);
            }
            assert!(
                separated(agent, send),
                "{width}x{height}: Agent必须让出真实Send按钮"
            );
            assert!(separated(input, agent) && separated(input, send));
            assert!(separated(model, send) && separated(model, agent));
            if super::super::super::geometry::compact(panel) {
                assert_eq!(model.width, 0., "不绘制的model不应保留点击范围");
                if width < 320. {
                    assert!(input.width >= width - 40.);
                }
            }
            let new = super::super::super::geometry::new_session_rect(panel);
            let settings = super::super::super::geometry::settings_rect(panel);
            let more = super::super::super::geometry::more_rect(panel);
            assert_eq!(new.width, 24.);
            assert_eq!(settings.width, 24.);
            assert_eq!(more.width, 24.);
            assert!(separated(new, settings) && separated(settings, more));
            assert!(new.x >= panel.x && more.right() <= panel.right());
        }
    }
}
#[test]
fn ai_controls_v2_header_more_routes_original_menu_without_creating_an_author() {
    let (mut runtime, _ctx) = fixture(180., 600.);
    let panel = bounds_for(&mut runtime, "ai_assistant");
    let identity = root(&mut runtime).read_state(|state| state.ai_input.id());
    let more = super::super::super::geometry::more_rect(panel);
    click(&mut runtime, more);
    assert!(
        root(&mut runtime).context_menu.is_open(),
        "More必须打开原Chat菜单"
    );
    assert_eq!(
        root(&mut runtime).read_state(|state| state.ai_input.id()),
        identity
    );
    assert!(root(&mut runtime).take_host_commands().is_empty());
}
