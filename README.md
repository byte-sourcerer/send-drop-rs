# send-drop

`SendDrop` describes one operation on an owned value that has crossed a
thread boundary. The receiving thread may destroy it. The trait alone gives
that thread no permission to use the value.

This experimental `no_std` crate uses nightly Rust's
[`#[marker]`](https://doc.rust-lang.org/unstable-book/language-features/marker-trait-attr.html)
to allow overlapping proofs. `ManuallyDrop<u32>`, for example, qualifies both
because it is `Send` and because it suppresses destruction of the inner value.

```rust
use send_drop::SendDrop;
use std::sync::MutexGuard;

fn can_dispose<T: SendDrop>() {}
can_dispose::<String>();
can_dispose::<&mut MutexGuard<'_, u32>>();
```

The second example is a borrow. Destroying the borrow leaves the guard
with its owner, whereas moving the guard itself could unlock the mutex on
the wrong thread. Neither the guard nor `Rc<u32>` qualifies.

## Using the trait

```toml
[dependencies]
send-drop = { git = "https://github.com/byte-sourcerer/send-drop-rs" }
```

Read the safety contract on [`SendDrop`] before adding an unsafe impl.
The default `alloc` feature includes structural impls for `Box` and `Vec`.
Disable default features for a core-only build. The crate never spawns a
thread. See [send-view](https://github.com/byte-sourcerer/send-view-rs)
for a wrapper that combines this guarantee with `Sync`.

## Verification

Run `cargo test` and `cargo test --no-default-features` from this checkout.
