//! 真实运行时确认浏览、筛选和取消无结果，长列表末项及清空可显式确认。
use super::*;
use crate::core::{TextEvent, Theme};

fn picker_fixture() -> AssetPicker {
    let entries = (0..80)
        .map(|index| AssetPickerEntry {
            item: AssetItem::new(
                format!("tex:{index}"),
                format!("texture_{index}.png"),
                if index % 2 == 0 {
                    "Assets/Stone"
                } else {
                    "Assets/Plants"
                },
                AssetType::Image,
            ),
            enabled: index != 78,
        })
        .chain(std::iter::once(AssetPickerEntry {
            item: AssetItem::new("mesh", "mesh.glb", "Assets/Models", AssetType::Model),
            enabled: true,
        }))
        .collect();
    let mut picker = AssetPicker::default();
    picker.set_viewport(1280.0, 900.0);
    picker.open("纹理".into(), AssetType::Image, entries, None);
    picker.update_transform(&Transform2D::identity());
    picker
}

fn root(runtime: &mut crate::UiRuntime) -> &mut AssetPicker {
    runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<AssetPicker>()
        .unwrap()
}

#[test]
fn asset_picker_runtime_has_no_implicit_selection_and_search_cancel_preserves_reference() {
    let mut runtime = crate::UiRuntime::new(picker_fixture());
    let input = &root(&mut runtime).search;
    let point = input.transform.local_rect_to_world(input.local_bounds());
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        point.x + 20.0,
        point.y + 12.0,
    )));
    assert_eq!(runtime.overlays().len(), 1);
    assert!(root(&mut runtime).selected.is_none());
    assert_eq!(root(&mut runtime).visible.len(), 80);
    runtime.dispatch_event(&UiEvent::Text(TextEvent {
        text: "texture_79".into(),
    }));
    assert_eq!(root(&mut runtime).visible.len(), 1);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    assert!(!root(&mut runtime).is_open());
    assert!(root(&mut runtime).take_result().is_none());
}

#[test]
fn asset_picker_last_resource_unavailable_and_explicit_clear_share_original_geometry() {
    let mut picker = picker_fixture();
    let mut ctx = EventCtx::default();
    picker.selected = Some("tex:79".into());
    picker.keep_selection_visible();
    assert!(picker.scroll > 0.0);
    assert!(
        picker
            .tile_rects()
            .iter()
            .any(|(index, rect)| picker.entries[*index].item.id == "tex:79"
                && rect.bottom() <= picker.grid_rect().bottom() + 1.0)
    );
    picker.confirm_selection(&mut ctx);
    assert_eq!(
        picker.take_result(),
        Some(AssetPickerResult::Selected("tex:79".into()))
    );
    let mut picker = picker_fixture();
    picker.selected = Some("tex:78".into());
    picker.confirm_selection(&mut ctx);
    assert!(picker.take_result().is_none());
    picker.clear.clicked = true;
    picker.process_buttons(&mut ctx);
    assert_eq!(picker.take_result(), Some(AssetPickerResult::Cleared));
}

#[test]
fn asset_picker_folder_and_narrow_render_keep_controls_inside_dialog() {
    let mut picker = picker_fixture();
    picker.folder.set_value("Assets/Stone");
    picker.synchronize_controls(&mut EventCtx::default());
    assert_eq!(picker.visible.len(), 40);
    for width in [360.0, 540.0, 1024.0] {
        picker.set_viewport(width, 720.0);
        let dialog = picker.dialog_rect();
        for rect in [
            picker
                .search
                .transform
                .local_rect_to_world(picker.search.local_bounds()),
            picker
                .folder
                .transform
                .local_rect_to_world(picker.folder.local_bounds()),
            picker
                .confirm
                .transform
                .local_rect_to_world(picker.confirm.local_bounds()),
            picker
                .clear
                .transform
                .local_rect_to_world(picker.clear.local_bounds()),
        ] {
            assert!(rect.x >= dialog.x && rect.right() <= dialog.right() + 0.01);
            assert!(rect.y >= dialog.y && rect.bottom() <= dialog.bottom() + 0.01);
        }
        let mut ctx = UIRenderContext::new_headless(width as u32, 720, Theme::light());
        Component::render(&mut picker, &mut ctx);
        assert!(!ctx.shape_renderer.vertices.is_empty());
    }
}

#[test]
fn asset_picker_real_runtime_supports_repeated_scrollbar_drag_and_trapped_tab() {
    let mut runtime = crate::UiRuntime::new(picker_fixture());
    for downward in [true, false] {
        let metrics = root(&mut runtime).scrollbar().unwrap();
        let from = Point::new(metrics.thumb.x + 3.0, metrics.thumb.y + 8.0);
        let to = Point::new(
            from.x,
            if downward {
                metrics.track.bottom() - 8.0
            } else {
                metrics.track.y + 8.0
            },
        );
        runtime.dispatch_event(&UiEvent::pointer_down(from));
        runtime.dispatch_event(&UiEvent::pointer_move(to));
        runtime.dispatch_event(&UiEvent::pointer_up(to));
        if downward {
            assert!(root(&mut runtime).scroll > 0.0);
        } else {
            assert!(root(&mut runtime).scroll < 1.0);
        }
    }
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    assert!(root(&mut runtime).is_open());
    assert!(root(&mut runtime).take_result().is_none());
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    assert!(runtime.overlays().is_empty());
    assert!(runtime.pointer_capture().is_none());
}
