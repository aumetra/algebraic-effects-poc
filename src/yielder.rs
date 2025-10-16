use core::{any::TypeId, future::Future, task::Poll};

use crate::waker::EffectItem;

async fn yield_thing<E>(item: E) -> E::Return
where
    E: Effect,
{
    let mut item = Some(item);
    let mut recv = None;
    core::future::poll_fn(|cx| {
        if item.is_none() {
            return Poll::Ready(());
        }

        let mut frame = crate::waker::find_frame(cx.waker());
        let out_ptr = loop {
            let curr_frame = frame.expect("no matching stream frame found");
            if curr_frame.effect_type == TypeId::of::<E>() {
                let mut out_ptr = curr_frame.out_ref.cast::<Option<EffectItem<E>>>();

                // the pointer is _always_ initialized to `None`.
                #[allow(unsafe_code)]
                break unsafe { out_ptr.as_mut() };
            }

            frame = {
                // we always set this to a valid pointer to an option
                #[allow(unsafe_code)]
                unsafe {
                    *curr_frame.prev.as_ref()
                }
            };
        };

        assert!(out_ptr.is_none(), "double yield. slow down, bestie");
        let (sender, receiver) = async_oneshot::oneshot();
        *out_ptr = Some(EffectItem {
            item: item.take().unwrap(),
            responder: sender,
        });

        recv = Some(receiver);

        Poll::Pending
    })
    .await;

    recv.unwrap().await.unwrap()
}

/// Trait implemented to make an effect actually happen
pub trait Effect: Sized + 'static {
    /// Type of the value that is being returned
    type Return;

    /// Process an effect. Panics if it's not installed
    fn process(item: Self) -> impl Future<Output = Self::Return> {
        yield_thing(item)
    }
}
