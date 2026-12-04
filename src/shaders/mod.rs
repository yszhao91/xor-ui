// shaders/mod.rs
// WGSL 着色器模块

pub const UI_SHADER: &str = include_str!("ui.wgsl");

#[cfg(test)]
mod tests {
    use super::UI_SHADER;

    #[test]
    fn every_display_color_fragment_path_converts_srgb_to_linear() {
        assert!(
            UI_SHADER.contains("fn srgb_channel_to_linear(channel: f32)"),
            "the shared shader must own the sRGB transfer function"
        );
        assert_eq!(
            UI_SHADER.matches("srgb_to_linear(input.color.rgb)").count(),
            3,
            "shape, text-mask, and image-tint paths must share one color-space contract"
        );
        assert!(
            UI_SHADER.contains("return vec4<f32>(sampled.rgb, sampled.a * input.color.a);"),
            "color glyphs and images sampled from sRGB textures are already linearized by the GPU"
        );
    }
}
