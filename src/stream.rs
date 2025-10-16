use crate::{waker::EffectItem, yielder::Effect};
use core::{
    future::Future,
    hint::unreachable_unchecked,
    marker::PhantomData,
    pin::Pin,
    task::{self, Poll},
};
use futures_core::{FusedStream, Stream};
use pin_project_lite::pin_project;

#[inline]
pub fn init<F, Fut, Item>(func: F) -> impl Stream<Item = EffectItem<Item>>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = ()>,
    Item: Effect,
{
    AsynkStrim::Initial { func: Some(func) }
}

pin_project! {
    /// IMPORTANT: Never EVER EVER create this stream in the state `Initial` with the `func` parameter set to `None`
    /// Doing this will trigger undefined behaviour.
    ///
    /// IMPORTANT: Never EVER EVER construct a stream in the `MarkerStuff` state.
    /// Doing this will trigger undefined behaviour.
    #[project = AsynkStrimProj]
    #[project(!Unpin)]
    enum AsynkStrim<F, Fut, Item> {
        Initial {
            func: Option<F>,
        },
        Progress {
            #[pin]
            fut: Fut,
        },
        Done,
        MarkerStuff {
            _item: PhantomData<Item>,
        }
    }
}

impl<F, Fut, Item> Stream for AsynkStrim<F, Fut, Item>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = ()>,
    Item: Effect,
{
    type Item = EffectItem<Item>;

    #[inline]
    fn poll_next(mut self: Pin<&mut Self>, cx: &mut task::Context<'_>) -> Poll<Option<Self::Item>> {
        loop {
            match self.as_mut().project() {
                AsynkStrimProj::Initial { func } => {
                    // at the end of the function we transition into the progress state.
                    // this state is never initialized with `func` set to `None`.
                    //
                    // we actually only do this to be able to use `.take()` to remove the function from the future.
                    #[allow(unsafe_code)]
                    let func = unsafe { func.take().unwrap_unchecked() };
                    let fut = func();

                    self.set(Self::Progress { fut });
                }
                AsynkStrimProj::Progress { fut, .. } => {
                    let mut out = None;
                    let poll_output =
                        crate::waker::with_context(cx.waker(), &mut out, |cx| fut.poll(cx));

                    match (poll_output, out) {
                        (Poll::Ready(()), ..) => self.set(AsynkStrim::Done),
                        (Poll::Pending, Some(item)) => break Poll::Ready(Some(item)),
                        (Poll::Pending, None) => break Poll::Pending,
                    }
                }
                AsynkStrimProj::Done => break Poll::Ready(None),
                AsynkStrimProj::MarkerStuff { .. } => {
                    // the state machine will never enter this state.
                    // documented on the state machine level.
                    #[allow(unsafe_code)]
                    unsafe {
                        unreachable_unchecked()
                    }
                }
            }
        }
    }
}

impl<F, Fut, Item> FusedStream for AsynkStrim<F, Fut, Item>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = ()>,
    Item: Effect,
{
    #[inline]
    fn is_terminated(&self) -> bool {
        matches!(self, Self::Done)
    }
}
