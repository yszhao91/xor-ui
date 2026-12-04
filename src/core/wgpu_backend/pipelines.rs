//! 原Uniform/纹理绑定布局与PSO装配；不得新增shader、格式或绘制分支。
use wgpu::util::DeviceExt;

pub(super) struct PipelineResources {
    pub pipeline: wgpu::RenderPipeline,
    pub text_pipeline: wgpu::RenderPipeline,
    pub image_pipeline: wgpu::RenderPipeline,
    pub uniform_buffer: wgpu::Buffer,
    pub bind_group: wgpu::BindGroup,
}

pub(super) fn create(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    sample_count: u32,
    logical_width: f32,
    logical_height: f32,
) -> PipelineResources {
    // 加载着色器
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("UI Shader"),
        source: wgpu::ShaderSource::Wgsl(crate::shaders::UI_SHADER.into()),
    });

    // Create the uniform buffer shared by the shape and text pipelines.
    let uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("Uniform Buffer"),
        contents: bytemuck::cast_slice(&[
            logical_width,
            logical_height, // screen_size
            0.0f32,
            0.0f32, // _padding
            1.0f32,
            0.0f32, // transform column 0 (m11, m21)
            0.0f32,
            1.0f32, // transform column 1 (m12, m22)
            0.0f32,
            0.0f32, // transform column 2 (m13, m23)
            0.0f32,
            0.0f32, // _padding2
        ]),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });

    // 创建绑定组布局
    let uniform_bind_group_layout =
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
            label: Some("uniform_bind_group_layout"),
        });

    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        layout: &uniform_bind_group_layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: uniform_buffer.as_entire_binding(),
        }],
        label: Some("uniform_bind_group"),
    });

    // 创建文本渲染管线的绑定组布局
    let text_bind_group_layout =
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
            label: Some("text_bind_group_layout"),
        });

    let pipeline = super::shape_pipeline::create(
        device,
        &shader,
        &uniform_bind_group_layout,
        format,
        sample_count,
    );
    let (text_pipeline, image_pipeline) = super::texture_pipelines::create(
        device,
        &shader,
        &uniform_bind_group_layout,
        &text_bind_group_layout,
        format,
        sample_count,
    );
    PipelineResources {
        pipeline,
        text_pipeline,
        image_pipeline,
        uniform_buffer,
        bind_group,
    }
}
