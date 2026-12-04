// UI 着色器 - 支持形状和文字渲染
// 文字渲染使用字体纹理

struct VertexInput {
    @location(0) position: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) uv: vec2<f32>,
}

struct TextVertexInput {
    @location(0) position: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) content: f32,
}

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) content: f32,
}

struct Uniforms {
    screen_size: vec2<f32>,
    _padding: vec2<f32>,
    // 3x3 变换矩阵 (row-major)
    // | m11  m12  m13 |
    // | m21  m22  m23 |
    // | 0    0    1   |
    transform: mat3x2<f32>,  // WGSL 使用列主序，存储前两行
    _padding2: vec2<f32>,
}

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

@group(1) @binding(0)
var font_texture: texture_2d<f32>;

@group(1) @binding(1)
var font_sampler: sampler;

fn srgb_channel_to_linear(channel: f32) -> f32 {
    if channel <= 0.04045 {
        return channel / 12.92;
    }
    return pow((channel + 0.055) / 1.055, 2.4);
}

fn srgb_to_linear(color: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(
        srgb_channel_to_linear(color.r),
        srgb_channel_to_linear(color.g),
        srgb_channel_to_linear(color.b),
    );
}

@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    var output: VertexOutput;

    // 应用 GPU 变换矩阵
    // transform 是 mat3x2，表示 3x3 矩阵的前两行
    // [m11, m21]  [m12, m22]  [m13, m23]  (列主序)
    let pos_homogeneous = vec3<f32>(input.position, 1.0);

    // 手动矩阵乘法: [m11 m12 m13] * [x]   = m11*x + m12*y + m13
    //                [m21 m22 m23]   [y]     m21*x + m22*y + m23
    //                                [1]
    let transformed_x = uniforms.transform[0].x * input.position.x +
                        uniforms.transform[1].x * input.position.y +
                        uniforms.transform[2].x;
    let transformed_y = uniforms.transform[0].y * input.position.x +
                        uniforms.transform[1].y * input.position.y +
                        uniforms.transform[2].y;

    // 转换到 NDC 坐标
    let ndc_x = (transformed_x / uniforms.screen_size.x) * 2.0 - 1.0;
    let ndc_y = 1.0 - (transformed_y / uniforms.screen_size.y) * 2.0;

    output.position = vec4<f32>(ndc_x, ndc_y, 0.0, 1.0);
    output.color = input.color;
    output.uv = input.uv;
    output.content = 0.0;

    return output;
}

@vertex
fn vs_text(input: TextVertexInput) -> VertexOutput {
    var output: VertexOutput;
    let transformed_x = uniforms.transform[0].x * input.position.x +
                        uniforms.transform[1].x * input.position.y +
                        uniforms.transform[2].x;
    let transformed_y = uniforms.transform[0].y * input.position.x +
                        uniforms.transform[1].y * input.position.y +
                        uniforms.transform[2].y;
    let ndc_x = (transformed_x / uniforms.screen_size.x) * 2.0 - 1.0;
    let ndc_y = 1.0 - (transformed_y / uniforms.screen_size.y) * 2.0;
    output.position = vec4<f32>(ndc_x, ndc_y, 0.0, 1.0);
    output.color = input.color;
    output.uv = input.uv;
    output.content = input.content;
    return output;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    // 纯色渲染（用于形状）
    // Public theme and component colors use display-referred sRGB values.
    // The render target is also sRGB, so provide linear-light RGB and let the
    // attachment perform the single final sRGB encoding.
    return vec4<f32>(srgb_to_linear(input.color.rgb), input.color.a);
}

@fragment
fn fs_text(input: VertexOutput) -> @location(0) vec4<f32> {
    let sampled = textureSample(font_texture, font_sampler, input.uv);
    if input.content > 0.5 {
        return vec4<f32>(sampled.rgb, sampled.a * input.color.a);
    }
    // Swash provides geometric glyph coverage. Feeding that coverage directly
    // into linear-light blending makes small native UI text look much lighter
    // than the same display color in desktop text rasterizers. Convert the
    // coverage before blending so thin CJK and Latin strokes retain their
    // intended visual weight without changing the semantic text color.
    let coverage = 1.0 - pow(1.0 - sampled.a, 2.2);
    return vec4<f32>(srgb_to_linear(input.color.rgb), input.color.a * coverage);
}

@fragment
fn fs_image(input: VertexOutput) -> @location(0) vec4<f32> {
    let sampled = textureSample(font_texture, font_sampler, input.uv);
    return sampled * vec4<f32>(srgb_to_linear(input.color.rgb), input.color.a);
}
