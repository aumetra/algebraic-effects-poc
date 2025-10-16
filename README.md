# algebraic-effects

Did you ever want to use algebraic effects on stable Rust? And did you want it macro-free?
And did you want to use it on no_std with only alloc support?
No?

Well, now you can!

This is a fork of my [asynk-strim](https://github.com/aumetra/asynk-strim) crate using the same waker-based approach to
yield up to the correct stream.

I just glued that together with `async-oneshot` and changed the internal routing logic to route by `TypeId`.

And boom. `algebraic-effects` was born. We essentially just piggy-back off of async. 

## License

Licensed under tither the MIT or Apache 2.0 license (at your choosing)
