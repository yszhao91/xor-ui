//! Surface 存储格式与颜色附件视图的唯一选择合同，不通过 Shader 猜测或补偿 gamma。
//!
//! 来源核查（2026-12-02）：lock 中 wgpu 29.0.3 `backend/webgpu.rs:3846` 仅报告
//! Rgba8Unorm/Bgra8Unorm/Rgba16Float；其 configure 会传递 view_formats。
//! wgpu-types 29.0.1 `surface.rs:233` 允许同格式的 sRGB 变体视图：
//! <https://docs.rs/wgpu-types/29.0.1/wgpu_types/struct.SurfaceConfiguration.html#structfield.view_formats>
//! <https://docs.rs/wgpu/29.0.3/src/wgpu/backend/webgpu.rs.html>
use wgpu::TextureFormat;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SurfaceFormats {
    /// 交换链/浏览器 Canvas 接受的实际存储格式。
    pub base: TextureFormat,
    /// PSO、MSAA、resolve 和外部 Canvas 共用的实际颜色附件格式。
    pub render: TextureFormat,
}

impl SurfaceFormats {
    /// 原生只接受已报告的 sRGB；Web 可声明对应 Unorm 的 sRGB 视图。
    /// 不将浮点、压缩或其它格式隐式视为可正确输出的 sRGB 附件。
    pub fn select(formats: &[TextureFormat], allow_srgb_view: bool) -> Option<Self> {
        if let Some(format) = super::initialization::select_srgb_surface_format(formats) {
            return Some(Self {
                base: format,
                render: format,
            });
        }
        if !allow_srgb_view {
            return None;
        }
        formats.iter().find_map(|&base| {
            let render = match base {
                TextureFormat::Rgba8Unorm => TextureFormat::Rgba8UnormSrgb,
                TextureFormat::Bgra8Unorm => TextureFormat::Bgra8UnormSrgb,
                _ => return None,
            };
            Some(Self { base, render })
        })
    }

    /// 相同格式无需额外许可；Web 跨 sRGB 视图必须显式写入 SurfaceConfiguration。
    pub fn view_formats(self) -> Vec<TextureFormat> {
        if self.base == self.render {
            Vec::new()
        } else {
            vec![self.render]
        }
    }
}

#[cfg(test)]
mod tests;
