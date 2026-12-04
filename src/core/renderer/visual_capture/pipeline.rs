//! 视觉证据使用生产着色器、相同顶点 ABI 和 sRGB 输出。
use wgpu::*;

pub(super) const FORMAT: TextureFormat = TextureFormat::Rgba8UnormSrgb;

pub(super) struct Pipelines {
    pub shape: RenderPipeline,
    pub image: RenderPipeline,
    pub text: RenderPipeline,
    pub uniform_layout: BindGroupLayout,
    pub atlas_layout: BindGroupLayout,
}

impl Pipelines {
    pub fn new(device: &Device) -> Self {
        let uniform_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("UI capture uniform"),
            entries: &[BindGroupLayoutEntry {
                binding: 0,
                visibility: ShaderStages::VERTEX,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let atlas_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("UI capture atlas"),
            entries: &[
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: true },
                        view_dimension: TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 1,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Sampler(SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let shape = create(device, &uniform_layout, &atlas_layout, false, "fs_main");
        let image = create(device, &uniform_layout, &atlas_layout, true, "fs_image");
        let text = create(device, &uniform_layout, &atlas_layout, true, "fs_text");
        Self {
            shape,
            image,
            text,
            uniform_layout,
            atlas_layout,
        }
    }
}

fn create(
    device: &Device,
    uniform: &BindGroupLayout,
    atlas: &BindGroupLayout,
    text: bool,
    fragment: &str,
) -> RenderPipeline {
    let shader = device.create_shader_module(ShaderModuleDescriptor {
        label: Some("production UI shader for capture"),
        source: ShaderSource::Wgsl(include_str!("../../../shaders/ui.wgsl").into()),
    });
    let groups = if text {
        vec![Some(uniform), Some(atlas)]
    } else {
        vec![Some(uniform)]
    };
    let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &groups,
        immediate_size: 0,
    });
    let mut attrs = vertex_attr_array![0=>Float32x2,1=>Float32x4,2=>Float32x2].to_vec();
    if text {
        attrs.push(VertexAttribute {
            format: VertexFormat::Float32,
            offset: 32,
            shader_location: 3,
        });
    }
    device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some(fragment),
        layout: Some(&layout),
        vertex: VertexState {
            module: &shader,
            entry_point: Some(if text { "vs_text" } else { "vs_main" }),
            compilation_options: Default::default(),
            buffers: &[VertexBufferLayout {
                array_stride: if text { 36 } else { 32 },
                step_mode: VertexStepMode::Vertex,
                attributes: &attrs,
            }],
        },
        fragment: Some(FragmentState {
            module: &shader,
            entry_point: Some(fragment),
            compilation_options: Default::default(),
            targets: &[Some(ColorTargetState {
                format: FORMAT,
                blend: Some(BlendState::ALPHA_BLENDING),
                write_mask: ColorWrites::ALL,
            })],
        }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: MultisampleState {
            count: 4,
            ..Default::default()
        },
        multiview_mask: None,
        cache: None,
    })
}
