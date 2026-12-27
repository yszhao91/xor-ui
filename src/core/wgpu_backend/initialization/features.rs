//! 可选设备特性按独立完整组合请求；Adapter存在能力不等于Device已经授权。

/// 原时间戳/MDI组合与BC纹理特性分别按实际Adapter支持请求；Device授权另验。
pub(in crate::core::wgpu_backend) fn requested_device_features(
    adapter_features: wgpu::Features,
) -> wgpu::Features {
    let bundles = [
        wgpu::Features::TEXTURE_COMPRESSION_BC,
        wgpu::Features::PRIMITIVE_INDEX,
        wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS,
        wgpu::Features::MULTI_DRAW_INDIRECT_COUNT | wgpu::Features::INDIRECT_FIRST_INSTANCE,
    ];
    bundles
        .into_iter()
        .filter(|bundle| adapter_features.contains(*bundle))
        .fold(wgpu::Features::empty(), |requested, bundle| {
            requested | bundle
        })
}
