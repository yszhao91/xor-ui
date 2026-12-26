//! 原生UI与场景共用Device的有限准入；开放实际Storage/绑定与TAA五附件，不提升容量预算。

/// 保留原分辨率/其余downlevel请求；七个Storage允许线性可见性，八个允许LOD/空间。
/// 弱Adapter仍使用原UI降级策略；时域五附件不足由场景显式拒绝，不请求超出上限。
pub(in crate::core::wgpu_backend) fn requested_device_limits(
    adapter_limits: wgpu::Limits,
) -> wgpu::Limits {
    let mut requested = wgpu::Limits::downlevel_defaults().using_resolution(adapter_limits.clone());
    requested.max_storage_buffers_per_shader_stage =
        if adapter_limits.max_storage_buffers_per_shader_stage >= 6 {
            adapter_limits.max_storage_buffers_per_shader_stage.min(8)
        } else {
            requested
                .max_storage_buffers_per_shader_stage
                .min(adapter_limits.max_storage_buffers_per_shader_stage)
        };
    requested.max_bindings_per_bind_group = requested
        .max_bindings_per_bind_group
        .min(adapter_limits.max_bindings_per_bind_group);
    // TAA预测深度需要第五实际解析slot；数量资格不会预分配Texture或改变预算。
    requested.max_color_attachments = adapter_limits.max_color_attachments.min(5);
    // 单采样表面与不透明照明间传递三组完整浮点值，能力不足时保持原路径。
    if adapter_limits.max_color_attachments >= 7
        && adapter_limits.max_color_attachment_bytes_per_sample >= 72
        && adapter_limits.max_sampled_textures_per_shader_stage >= 32
    {
        requested.max_color_attachments = 7;
        requested.max_color_attachment_bytes_per_sample = 72;
        // 额外两张全精度材质附件只声明设备能力，不预分配。
        if adapter_limits.max_color_attachments >= 8
            && adapter_limits.max_color_attachment_bytes_per_sample >= 88
        {
            requested.max_color_attachments = 8;
            requested.max_color_attachment_bytes_per_sample = 88;
        }
    }
    // 双normal统计+清漆+两高光槽+HDR/阴影及光学两槽/背景颜色深度与Sheen/AO/局部影加两局部反射Probe加静态光照共有32张实际FS纹理。
    // 只协商当前生产族的数量；不预分配、不改变任何资源字节预算。
    requested.max_sampled_textures_per_shader_stage =
        adapter_limits.max_sampled_textures_per_shader_stage.min(32);
    // 仅开放叠加材质层与局部影的实际数量；兼容弱Adapter，族准入仍在Renderer。
    requested.max_samplers_per_shader_stage = adapter_limits.max_samplers_per_shader_stage.min(18);
    requested.max_uniform_buffers_per_shader_stage =
        adapter_limits.max_uniform_buffers_per_shader_stage.min(12);
    requested.max_bind_groups =
        adapter_limits
            .max_bind_groups
            .min(if requested.max_color_attachments >= 7 {
                5
            } else {
                4
            });
    requested.max_dynamic_uniform_buffers_per_pipeline_layout = adapter_limits
        .max_dynamic_uniform_buffers_per_pipeline_layout
        .min(5);
    requested
}

#[cfg(test)]
mod tests;
