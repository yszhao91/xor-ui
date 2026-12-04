//! 验收使用真实共同帧 Copy/readback；参与者计数只证明历史发布，不代替 Surface 呈现。
use crate::core::wgpu_backend::{FrameStatus, WgpuFrameTarget};
use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};
use wgpu::util::DeviceExt;
use xor_gpu::{GpuContext, GpuFrameParticipant, GpuFrameSubmission, GpuFrameSubmitError};

#[derive(Default)]
pub(super) struct Publication {
    pub submitted: AtomicUsize,
    pub dropped: AtomicUsize,
}

struct Participant(Arc<Publication>);

impl GpuFrameParticipant for Participant {
    fn prepare(
        &mut self,
        _: &Arc<GpuContext>,
        _: &mut wgpu::CommandEncoder,
    ) -> Result<(), GpuFrameSubmitError> {
        Ok(())
    }

    fn submitted(self: Box<Self>, _: &GpuFrameSubmission) {
        self.0.submitted.fetch_add(1, Ordering::SeqCst);
    }
}

impl Drop for Participant {
    fn drop(&mut self) {
        self.0.dropped.fetch_add(1, Ordering::SeqCst);
    }
}

pub(super) struct Transfer {
    source: wgpu::Buffer,
    readback: wgpu::Buffer,
}

impl Transfer {
    pub fn new(device: &wgpu::Device) -> Self {
        let source = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("async contract source"),
            contents: &777_u32.to_ne_bytes(),
            usage: wgpu::BufferUsages::COPY_SRC,
        });
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("async contract readback"),
            size: 4,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        Self { source, readback }
    }

    pub fn reset(&self, context: &Arc<GpuContext>) {
        context
            .queue()
            .write_buffer(&self.readback, 0, &19_u32.to_ne_bytes());
        // write_buffer 只排队，必须在被测操作前独立提交并读回基线。
        // 不能依赖产品取消时的清屏/下一帧意外刷新，否则“未提交”会读到初始零值。
        let frame = context.create_frame_encoder(Some("async contract reset baseline"));
        context
            .submit_frame(frame.finish())
            .expect("测试预置独立提交");
        assert_eq!(self.read(context.device()), 19, "操作前真实 GPU 基线已就绪");
    }

    pub fn encode(&self, target: &mut WgpuFrameTarget<'_>, publication: &Arc<Publication>) {
        assert!(Arc::ptr_eq(target.gpu_context, target.encoder.context()));
        assert!(
            target.format.is_srgb(),
            "借出的视图和 UI 必须共用线性色彩链"
        );
        target
            .encoder
            .copy_buffer_to_buffer(&self.source, 0, &self.readback, 0, 4);
        target
            .encoder
            .claim_participant(publication)
            .expect("同帧首次登记")
            .install(Box::new(Participant(Arc::clone(publication))));
    }

    pub fn read(&self, device: &wgpu::Device) -> u32 {
        let (sender, receiver) = std::sync::mpsc::channel();
        self.readback
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |result| {
                sender.send(result).expect("回读接收端存在");
            });
        device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: Some(Duration::from_secs(10)),
            })
            .expect("GPU 完成回读");
        receiver
            .recv_timeout(Duration::from_secs(10))
            .expect("收到 map 回执")
            .expect("map 成功");
        let mapped = self.readback.slice(..).get_mapped_range();
        let value = u32::from_ne_bytes(mapped[..4].try_into().expect("四字节结果"));
        drop(mapped);
        self.readback.unmap();
        value
    }
}

pub(super) fn presented(status: FrameStatus) {
    assert!(
        matches!(
            status,
            FrameStatus::Presented | FrameStatus::RecoveredSurface
        ),
        "必须真实获取并呈现 Surface，不能以离屏或零尺寸冒充：{status:?}"
    );
}

pub(super) fn destroy_and_wait(context: &Arc<GpuContext>) -> xor_gpu::GpuDeviceLostInfo {
    context.device().destroy();
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        let _ = context.device().poll(wgpu::PollType::Poll);
        if let Err(loss) = context.ensure_available() {
            return loss;
        }
        assert!(
            Instant::now() < deadline,
            "真实 device destroy 必须触发失效回调"
        );
        std::thread::yield_now();
    }
}
