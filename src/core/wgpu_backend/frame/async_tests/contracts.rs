//! 公共入口真实执行：GPU 命令是否提交与 Surface 下一帧是否成功分别检查。
use super::support::{Publication, Transfer, destroy_and_wait, presented};
use crate::core::wgpu_backend::{
    FrameStatus, WgpuBackend, WgpuExternalFrameError, WgpuRenderError,
};
use std::{
    cell::Cell,
    future::{Future, pending, poll_fn},
    rc::Rc,
    sync::{Arc, atomic::Ordering},
    task::{Context, Poll, Waker},
};
use winit::window::Window;

pub(super) fn run(window: &Arc<Window>) {
    let mut backend = WgpuBackend::new(window).expect("实际共享 GPU 宿主必须可创建");
    let mut ui = backend.create_render_context().expect("原字体/UI 上下文");
    // 实际形状 PSO 的两个层次都编码，覆盖原 Canvas 插入点。
    ui.shape_renderer
        .add_rect(0.0, 0.0, 80.0, 80.0, [1.0, 0.0, 0.0, 1.0]);
    ui.external_shape_break = Some(ui.shape_renderer.indices.len() as u32);
    ui.shape_renderer
        .add_rect(80.0, 80.0, 80.0, 80.0, [0.0, 1.0, 0.0, 1.0]);
    let context = Arc::clone(backend.gpu_context());
    let validation = xor_gpu::GpuErrorScope::begin(context.device());
    let transfer = Transfer::new(context.device());
    let mut poll_context = Context::from_waker(Waker::noop());

    // 两次取消均已编码真实 GPU Copy/参与者并停在 await；异步附件由宿主拥有，
    // 尚未取得 Surface，因此不用假呈现或清屏归还；下一帧仍必须真实获取并呈现。
    for _ in 0..2 {
        transfer.reset(&context);
        let publication = Arc::new(Publication::default());
        let mut future = Box::pin(backend.render_with_external_typed_async(
            &mut ui,
            async |mut target| {
                transfer.encode(&mut target, &publication);
                pending::<()>().await;
                Ok::<(), u32>(())
            },
        ));
        assert!(future.as_mut().poll(&mut poll_context).is_pending());
        drop(future);
        assert_eq!(publication.submitted.load(Ordering::SeqCst), 0);
        assert_eq!(publication.dropped.load(Ordering::SeqCst), 1);
        assert_eq!(transfer.read(context.device()), 19, "取消不能执行候选 Copy");
        presented(backend.render(&mut ui).expect("取消后下一真实 Surface 帧"));
    }

    // 非 Send 的 Rc 被异步回调借用，目标在一次真正 Pending 后继续编码。
    let yielded = Rc::new(Cell::new(false));
    let publication = Arc::new(Publication::default());
    let status = pollster::block_on(backend.render_with_external_typed_async(
        &mut ui,
        async |mut target| {
            poll_fn(|cx| {
                if yielded.replace(true) {
                    Poll::Ready(())
                } else {
                    cx.waker().wake_by_ref();
                    Poll::Pending
                }
            })
            .await;
            transfer.encode(&mut target, &publication);
            Ok::<(), u32>(())
        },
    ))
    .expect("同一目标跨 await 成功");
    presented(status);
    assert!(yielded.get());
    assert_eq!(transfer.read(context.device()), 777);
    assert_eq!(publication.submitted.load(Ordering::SeqCst), 1);

    transfer.reset(&context);
    let publication = Arc::new(Publication::default());
    let original_error = Box::new(0x9876_u32);
    let original_pointer = (&*original_error) as *const u32;
    let error = pollster::block_on(backend.render_with_external_typed_async(
        &mut ui,
        async |mut target| {
            transfer.encode(&mut target, &publication);
            Err(original_error)
        },
    ))
    .expect_err("外部失败不得成功提交");
    let WgpuExternalFrameError::External(error) = error else {
        panic!("不能改写外部错误");
    };
    assert_eq!((&*error) as *const u32, original_pointer, "保留原错误实例");
    assert_eq!(transfer.read(context.device()), 19);
    assert_eq!(publication.submitted.load(Ordering::SeqCst), 0);
    presented(
        backend
            .render(&mut ui)
            .expect("错误后真实 Surface 可继续呈现"),
    );

    // 帧末已经取得 Surface 后共同帧 prepare 拒绝，仍沿原失败清屏，不能降级成 String。
    let owner = Arc::new(123_u32);
    let rejected = pollster::block_on(backend.render_with_external_typed_async(
        &mut ui,
        async |target| {
            drop(
                target
                    .encoder
                    .claim_participant(&owner)
                    .expect("登记未完成参与者"),
            );
            Ok::<(), u32>(())
        },
    ));
    assert!(matches!(
        rejected,
        Err(WgpuExternalFrameError::Surface(
            WgpuRenderError::FrameSubmission(xor_gpu::GpuFrameSubmitError::UninstalledParticipant)
        ))
    ));
    presented(backend.render(&mut ui).expect("提交拒绝后仍可获取下一帧"));

    // 同步入口继续走同一事务；离屏状态与真实呈现严格区分。
    let publication = Arc::new(Publication::default());
    presented(
        backend
            .render_with_external_typed(&mut ui, |target| {
                transfer.encode(target, &publication);
                Ok::<(), u32>(())
            })
            .expect("同步入口保留"),
    );
    assert_eq!(publication.submitted.load(Ordering::SeqCst), 1);
    assert_eq!(
        pollster::block_on(backend.prepare_with_external_async(&mut ui, async |_| Ok(()),))
            .expect("异步准备"),
        FrameStatus::PreparedOffscreen
    );
    backend.resize(0, 0);
    let called = Cell::new(false);
    assert_eq!(
        pollster::block_on(backend.render_with_external_async(&mut ui, async |_| {
            called.set(true);
            Ok(())
        }))
        .expect("零尺寸跳过"),
        FrameStatus::SkippedZeroSize
    );
    assert!(!called.get());
    let size = window.inner_size();
    backend.resize(size.width, size.height);
    presented(backend.render(&mut ui).expect("恢复非零尺寸"));
    pollster::block_on(validation.finish()).expect("上述实际 GPU 命令不得触发验证错误");

    // await 中真实设备销毁；恢复回调成功仍必须在 UI/submit 前拒绝该来源。
    let resume = Cell::new(false);
    let publication = Arc::new(Publication::default());
    let mut future = Box::pin(backend.render_with_external_typed_async(
        &mut ui,
        async |mut target| {
            transfer.encode(&mut target, &publication);
            poll_fn(|_| {
                if resume.get() {
                    Poll::Ready(())
                } else {
                    Poll::Pending
                }
            })
            .await;
            Ok::<(), u32>(())
        },
    ));
    assert!(future.as_mut().poll(&mut poll_context).is_pending());
    let loss = destroy_and_wait(&context);
    resume.set(true);
    let Poll::Ready(Err(WgpuExternalFrameError::Surface(WgpuRenderError::DeviceLost(actual)))) =
        future.as_mut().poll(&mut poll_context)
    else {
        panic!("晚到设备失效必须在提交前拒绝");
    };
    assert_eq!(actual, loss, "保留同来源原失效信息");
    drop(future);
    assert_eq!(publication.submitted.load(Ordering::SeqCst), 0);
    assert_eq!(publication.dropped.load(Ordering::SeqCst), 1);
}
