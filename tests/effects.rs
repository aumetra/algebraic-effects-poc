use algebraic_effects::Effect;
use futures_lite::{future, StreamExt};

#[test]
fn can_effect() {
    future::block_on(async {
        let print_effect = algebraic_effects::effect_fn::<_, PrintEffect, _>(|| async {
            let is_one = algebraic_effects::effect_fn::<_, IsOneEffect, _>(|| async {
                PrintEffect::process(PrintEffect {
                    message: "hello world",
                })
                .await;

                assert!(!IsOneEffect::process(IsOneEffect { value: 12 }).await);
                assert!(IsOneEffect::process(IsOneEffect { value: 1 }).await);
            });

            futures_lite::pin!(is_one);

            while let Some(is_one_thing) = is_one.next().await {
                println!("received isone effect");

                let value = is_one_thing.item().value;
                println!("value: {value}");

                is_one_thing.resume(value == 1);
            }
        });

        futures_lite::pin!(print_effect);

        while let Some(effect) = print_effect.next().await {
            println!("received print effect");
            println!("printed this: {}", effect.item().message);

            effect.resume(());
        }
    })
}

struct IsOneEffect {
    value: usize,
}

impl Effect for IsOneEffect {
    type Return = bool;
}

struct PrintEffect {
    message: &'static str,
}

impl Effect for PrintEffect {
    type Return = ();
}
