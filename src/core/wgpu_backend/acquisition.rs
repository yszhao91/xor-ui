//! 原Surface acquire/outdated策略；设备失效不伪装成Surface恢复。
use super::{WgpuBackend, WgpuRenderError};
impl WgpuBackend {
    pub(super) fn acquire_frame(&self) -> Result<(wgpu::SurfaceTexture, bool), WgpuRenderError> {
        self.gpu_context
            .ensure_available()
            .map_err(WgpuRenderError::DeviceLost)?;
        let acquired = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(output) => (output, false),
            wgpu::CurrentSurfaceTexture::Suboptimal(output) => (output, true),
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.config);
                match self.surface.get_current_texture() {
                    wgpu::CurrentSurfaceTexture::Success(output)
                    | wgpu::CurrentSurfaceTexture::Suboptimal(output) => (output, true),
                    wgpu::CurrentSurfaceTexture::Timeout => {
                        return Err(WgpuRenderError::SurfaceTimeout);
                    }
                    wgpu::CurrentSurfaceTexture::Occluded => {
                        return Err(WgpuRenderError::SurfaceOccluded);
                    }
                    wgpu::CurrentSurfaceTexture::Outdated => {
                        return Err(WgpuRenderError::SurfaceOutdated);
                    }
                    wgpu::CurrentSurfaceTexture::Lost => {
                        return Err(WgpuRenderError::SurfaceLost);
                    }
                    wgpu::CurrentSurfaceTexture::Validation => {
                        return Err(WgpuRenderError::SurfaceValidation);
                    }
                }
            }
            wgpu::CurrentSurfaceTexture::Timeout => {
                return Err(WgpuRenderError::SurfaceTimeout);
            }
            wgpu::CurrentSurfaceTexture::Occluded => {
                return Err(WgpuRenderError::SurfaceOccluded);
            }
            wgpu::CurrentSurfaceTexture::Lost => {
                return Err(WgpuRenderError::SurfaceLost);
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                return Err(WgpuRenderError::SurfaceValidation);
            }
        };
        Ok(acquired)
    }
}
