//! 可选设备特性组合与原有Surface格式合同；不以CPU真值表宣称GPU能力。
use super::initialization::{requested_device_features, select_srgb_surface_format};

#[test]
fn device_features_enable_timestamp_queries_only_when_supported() {
    let timestamp_features =
        wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS;
    assert_eq!(
        requested_device_features(timestamp_features),
        timestamp_features
    );
    assert_eq!(
        requested_device_features(wgpu::Features::TIMESTAMP_QUERY),
        wgpu::Features::empty()
    );
    assert_eq!(
        requested_device_features(wgpu::Features::empty()),
        wgpu::Features::empty()
    );
}

#[test]
fn multi_draw_features_are_requested_only_as_a_complete_adapter_pair() {
    let pair = wgpu::Features::MULTI_DRAW_INDIRECT_COUNT | wgpu::Features::INDIRECT_FIRST_INSTANCE;
    for partial in [
        wgpu::Features::MULTI_DRAW_INDIRECT_COUNT,
        wgpu::Features::INDIRECT_FIRST_INSTANCE,
    ] {
        assert_eq!(requested_device_features(partial), wgpu::Features::empty());
    }
    assert_eq!(requested_device_features(pair), pair);
}

#[test]
fn timestamp_and_multi_draw_bundles_are_independent_and_ignore_unrelated_features() {
    let timestamps =
        wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS;
    let multi_draw =
        wgpu::Features::MULTI_DRAW_INDIRECT_COUNT | wgpu::Features::INDIRECT_FIRST_INSTANCE;
    assert_eq!(
        requested_device_features(
            timestamps | multi_draw | wgpu::Features::MAPPABLE_PRIMARY_BUFFERS
        ),
        timestamps | multi_draw
    );
    assert_eq!(
        requested_device_features(timestamps | wgpu::Features::INDIRECT_FIRST_INSTANCE),
        timestamps
    );
    assert_eq!(
        requested_device_features(multi_draw | wgpu::Features::TIMESTAMP_QUERY),
        multi_draw
    );
}

#[test]
fn surface_selection_requires_color_accurate_srgb_output() {
    assert_eq!(
        select_srgb_surface_format(&[
            wgpu::TextureFormat::Bgra8Unorm,
            wgpu::TextureFormat::Rgba8UnormSrgb,
            wgpu::TextureFormat::Bgra8UnormSrgb,
        ]),
        Some(wgpu::TextureFormat::Rgba8UnormSrgb)
    );
    assert_eq!(
        select_srgb_surface_format(&[
            wgpu::TextureFormat::Bgra8Unorm,
            wgpu::TextureFormat::Rgba8Unorm,
        ]),
        None
    );
}
