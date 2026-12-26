//! 实际Adapter能力不被原4-Storage请求遮挡；纯CPU合同不声称Device/GPU验收。
use super::requested_device_limits;

#[test]
fn actual_storage_caps_preserve_visibility_lod_thresholds_and_weak_fallback() {
    for storage in 0..=10 {
        let actual = wgpu::Limits {
            max_storage_buffers_per_shader_stage: storage,
            max_bindings_per_bind_group: 10,
            ..wgpu::Limits::default()
        };
        let requested = requested_device_limits(actual);
        assert!(requested.max_storage_buffers_per_shader_stage <= storage);
        assert!(requested.max_storage_buffers_per_shader_stage <= 8);
        // 这些是当前真实生产布局的资格：线性7个Storage/9绑定，LOD为8/10。
        assert_eq!(
            requested.max_storage_buffers_per_shader_stage >= 7,
            storage >= 7
        );
        assert_eq!(
            requested.max_storage_buffers_per_shader_stage >= 8,
            storage >= 8
        );
        if storage < 6 {
            assert!(requested.max_storage_buffers_per_shader_stage <= 4);
        }
    }
}

#[test]
fn actual_binding_caps_are_never_exceeded_and_lod_can_degrade_independently() {
    for bindings in [0, 7, 9, 10, 32, 1000, 2000] {
        let actual = wgpu::Limits {
            max_storage_buffers_per_shader_stage: 8,
            max_bindings_per_bind_group: bindings,
            ..wgpu::Limits::default()
        };
        let requested = requested_device_limits(actual);
        assert!(requested.max_bindings_per_bind_group <= bindings);
        assert!(
            requested.max_bindings_per_bind_group
                <= wgpu::Limits::downlevel_defaults().max_bindings_per_bind_group
        );
        assert_eq!(requested.max_bindings_per_bind_group >= 9, bindings >= 9);
        assert_eq!(requested.max_bindings_per_bind_group >= 10, bindings >= 10);
    }
}

#[test]
fn resolution_and_other_limits_keep_the_existing_request_policy() {
    let actual = wgpu::Limits {
        max_texture_dimension_1d: 16_384,
        max_texture_dimension_2d: 16_384,
        max_texture_dimension_3d: 4096,
        max_storage_buffers_per_shader_stage: 8,
        max_bindings_per_bind_group: 10,
        ..wgpu::Limits::default()
    };
    let requested = requested_device_limits(actual.clone());
    let mut previous = wgpu::Limits::downlevel_defaults().using_resolution(actual);
    assert_eq!(requested.max_texture_dimension_1d, 16_384);
    assert_eq!(requested.max_texture_dimension_2d, 16_384);
    assert_eq!(requested.max_texture_dimension_3d, 4096);
    // 除显式开放的生产布局数量外，不意外提高Buffer、纹理、工作组等既有请求。
    previous.max_storage_buffers_per_shader_stage = requested.max_storage_buffers_per_shader_stage;
    previous.max_bindings_per_bind_group = requested.max_bindings_per_bind_group;
    previous.max_color_attachments = requested.max_color_attachments;
    previous.max_sampled_textures_per_shader_stage =
        requested.max_sampled_textures_per_shader_stage;
    previous.max_samplers_per_shader_stage = requested.max_samplers_per_shader_stage;
    previous.max_uniform_buffers_per_shader_stage = requested.max_uniform_buffers_per_shader_stage;
    previous.max_bind_groups = requested.max_bind_groups;
    previous.max_dynamic_uniform_buffers_per_pipeline_layout =
        requested.max_dynamic_uniform_buffers_per_pipeline_layout;
    assert_eq!(requested, previous);
}

#[test]
fn e82_material_and_local_shadow_sampled_texture_request_uses_only_real_adapter_caps() {
    for textures in [0, 4, 8, 16, 17, 18, 20, 21, 22, 27, 28, 29, 30, 31, 32] {
        let actual = wgpu::Limits {
            max_sampled_textures_per_shader_stage: textures,
            ..Default::default()
        };
        let requested = requested_device_limits(actual);
        assert_eq!(
            requested.max_sampled_textures_per_shader_stage,
            textures.min(32)
        );
        assert_eq!(
            requested.max_sampled_textures_per_shader_stage >= 18,
            textures >= 18
        );
    }
}

#[test]
fn temporal_five_attachments_keep_actual_device_caps_and_original_byte_cost_budget() {
    for attachments in 0..=8 {
        let actual = wgpu::Limits {
            max_color_attachments: attachments,
            ..wgpu::Limits::default()
        };
        let requested = requested_device_limits(actual);
        assert_eq!(requested.max_color_attachments, attachments.min(5));
        assert_eq!(requested.max_color_attachments >= 5, attachments >= 5);
        assert_eq!(
            requested.max_color_attachment_bytes_per_sample,
            wgpu::Limits::downlevel_defaults().max_color_attachment_bytes_per_sample
        );
    }
}

#[test]
fn e78_glass_complete_device_caps_preserve_adapter_bounds_and_byte_budgets() {
    for available in [0, 3, 4, 8, 9, 10, 14, 15, 16, 21, 22, 32] {
        let adapter = wgpu::Limits {
            max_sampled_textures_per_shader_stage: available,
            max_samplers_per_shader_stage: available,
            max_uniform_buffers_per_shader_stage: available,
            max_bind_groups: available,
            max_dynamic_uniform_buffers_per_pipeline_layout: available,
            ..Default::default()
        };
        let requested = requested_device_limits(adapter);
        assert_eq!(
            requested.max_sampled_textures_per_shader_stage,
            available.min(32)
        );
        assert_eq!(requested.max_samplers_per_shader_stage, available.min(18));
        assert_eq!(
            requested.max_uniform_buffers_per_shader_stage,
            available.min(12)
        );
        assert_eq!(requested.max_bind_groups, available.min(4));
        assert_eq!(
            requested.max_dynamic_uniform_buffers_per_pipeline_layout,
            available.min(5)
        );
        let original = wgpu::Limits::downlevel_defaults();
        assert_eq!(requested.max_buffer_size, original.max_buffer_size);
        assert_eq!(
            requested.max_uniform_buffer_binding_size,
            original.max_uniform_buffer_binding_size
        );
        assert_eq!(
            requested.max_color_attachment_bytes_per_sample,
            original.max_color_attachment_bytes_per_sample
        );
    }
}

#[test]
fn full_float_surface_requests_seven_targets_only_when_all_caps_fit() {
    for (targets, bytes, textures, expected) in [
        (8, 128, 32, true),
        (8, 87, 32, true),
        (8, 88, 32, true),
        (7, 72, 32, true),
        (6, 72, 32, false),
        (7, 71, 32, false),
        (7, 72, 31, false),
    ] {
        let caps = wgpu::Limits {
            max_color_attachments: targets,
            max_color_attachment_bytes_per_sample: bytes,
            max_sampled_textures_per_shader_stage: textures,
            ..Default::default()
        };
        let actual = requested_device_limits(caps);
        let full = expected && targets == 8 && bytes >= 88;
        assert_eq!(
            actual.max_color_attachments,
            if full {
                8
            } else if expected {
                7
            } else {
                5
            }
        );
        assert_eq!(
            actual.max_color_attachment_bytes_per_sample,
            if full {
                88
            } else if expected {
                72
            } else {
                32
            }
        );
    }
}

#[test]
fn fifth_group_requires_full_targets_and_adapter_capacity() {
    for (groups, bytes, expected) in [(5, 72, 5), (8, 72, 5), (4, 72, 4), (5, 71, 4)] {
        let caps = wgpu::Limits {
            max_bind_groups: groups,
            max_color_attachments: 7,
            max_color_attachment_bytes_per_sample: bytes,
            max_sampled_textures_per_shader_stage: 32,
            ..Default::default()
        };
        assert_eq!(requested_device_limits(caps).max_bind_groups, expected);
    }
}
