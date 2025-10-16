//!
//! `no_std` algebraic effects on stable
//!

#![no_std]
#![forbid(rust_2018_idioms)]
#![deny(missing_docs, unsafe_code)]
#![warn(clippy::all, clippy::pedantic)]
#![allow(forbidden_lint_groups)]

use core::future::Future;
use futures_core::Stream;

mod stream;
mod waker;
mod yielder;

pub use self::waker::EffectItem;
pub use self::yielder::Effect;

/// Register an effect for the rest of the call stack
#[inline]
pub fn effect_fn<F, Item, Fut>(func: F) -> impl Stream<Item = EffectItem<Item>>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = ()>,
    Item: Effect,
{
    crate::stream::init(func)
}
