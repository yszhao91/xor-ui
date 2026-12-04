//! CPU 事务取消合同：注入候选 Future，复用实际生产顺序；不伪造设备故障或宣称 GPU 恢复验收。
use super::recover_slot_transaction;
use std::{
    cell::Cell,
    future::{Future, pending, ready},
    pin::Pin,
    rc::Rc,
    task::{Context, Poll, Waker},
};

fn poll_once<F: Future>(future: Pin<&mut F>) -> Poll<F::Output> {
    future.poll(&mut Context::from_waker(Waker::noop()))
}

struct Owner {
    id: u32,
    drops: Rc<Cell<u32>>,
}
impl Owner {
    fn new(id: u32, drops: &Rc<Cell<u32>>) -> Self {
        Self {
            id,
            drops: drops.clone(),
        }
    }
}
impl Drop for Owner {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

#[test]
fn cancelled_recovery_keeps_first_loss_and_retries_without_retiring_twice() {
    let drops = Rc::new(Cell::new(0));
    let retired = Cell::new(0);
    let mut backend = Some(Owner::new(1, &drops));
    let mut context = Some(Owner::new(2, &drops));
    let mut loss = None;
    for _ in 0..2 {
        let mut attempt = Box::pin(recover_slot_transaction(
            &mut loss,
            &mut backend,
            &mut context,
            |_| Some("first loss"),
            || retired.set(retired.get() + 1),
            |original| {
                assert_eq!(original, "first loss");
                pending::<Result<(Owner, Owner), &'static str>>()
            },
        ));
        assert!(poll_once(attempt.as_mut()).is_pending());
        // 取消正在等待候选的 Future，而非只检查孤立状态方法。
        drop(attempt);
        assert_eq!(loss, Some("first loss"));
        assert!(backend.is_none());
        assert!(context.is_none());
        assert_eq!(drops.get(), 2);
        assert_eq!(retired.get(), 1);
    }
    let mut retry = Box::pin(recover_slot_transaction(
        &mut loss,
        &mut backend,
        &mut context,
        |_| panic!("重试不能再查询已经退休的设备"),
        || panic!("重试不能重复退休外部资源"),
        |original| {
            assert_eq!(original, "first loss");
            ready(Ok::<_, &'static str>((
                Owner::new(3, &drops),
                Owner::new(4, &drops),
            )))
        },
    ));
    assert_eq!(
        poll_once(retry.as_mut()),
        Poll::Ready(Ok(Some("first loss")))
    );
    drop(retry);
    assert!(loss.is_none());
    assert_eq!(backend.as_ref().unwrap().id, 3);
    assert_eq!(context.as_ref().unwrap().id, 4);
    assert_eq!(drops.get(), 2);
}

#[test]
fn rebuild_failure_retains_loss_and_exact_error_for_retry() {
    let mut backend = Some(1);
    let mut context = Some(2);
    let mut loss = None;
    let retired = Cell::new(0);
    let mut failure = Box::pin(recover_slot_transaction(
        &mut loss,
        &mut backend,
        &mut context,
        |_| Some("original device"),
        || retired.set(retired.get() + 1),
        |_| ready(Err::<(u32, u32), _>("candidate failed")),
    ));
    assert_eq!(
        poll_once(failure.as_mut()),
        Poll::Ready(Err("candidate failed"))
    );
    drop(failure);
    assert_eq!(loss, Some("original device"));
    assert!(backend.is_none() && context.is_none());
    let mut retry = Box::pin(recover_slot_transaction(
        &mut loss,
        &mut backend,
        &mut context,
        |_| panic!("首故障必须沿原状态保留"),
        || retired.set(retired.get() + 1),
        |original| {
            assert_eq!(original, "original device");
            ready(Ok::<_, &'static str>((3, 4)))
        },
    ));
    assert_eq!(
        poll_once(retry.as_mut()),
        Poll::Ready(Ok(Some("original device")))
    );
    drop(retry);
    assert_eq!((backend, context, loss), (Some(3), Some(4), None));
    assert_eq!(retired.get(), 1);
}

#[test]
fn healthy_and_never_initialized_slots_do_not_start_recovery() {
    for (mut backend, mut context) in [(Some(1), Some(2)), (None, None)] {
        let before = (backend, context);
        let mut loss: Option<&str> = None;
        let mut attempt = Box::pin(recover_slot_transaction(
            &mut loss,
            &mut backend,
            &mut context,
            |_| None,
            || panic!("没有失效不能退休资源"),
            |_| -> std::future::Ready<Result<(u32, u32), &'static str>> {
                panic!("恢复不能冒充首次初始化")
            },
        ));
        assert_eq!(poll_once(attempt.as_mut()), Poll::Ready(Ok(None)));
        drop(attempt);
        assert_eq!((backend, context), before);
        assert!(loss.is_none());
    }
}
