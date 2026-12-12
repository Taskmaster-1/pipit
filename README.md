# Pipit

A Mac inbox for the things you promised and the replies you’re waiting for.

Pipit is designed to keep the original request next to each task, show what changed and let you decide when it’s done. A draft or an unrelated reply should never make a promise disappear.

## Development

The client uses Rust and [Rune](https://github.com/anomalyco/rune). Initial development targets macOS. Keep fixtures synthetic, keep private conversations out of logs and tests, and require explicit consent before reading from another app.

## Try the inbox

On a Mac with Xcode command line tools and rustup, run the following in the repository.

```sh
cargo run --locked
```

Choose **New** to enter a promise, the person and the original message. Use **Waiting** if the other person owes you a reply. Expand a row to review its source, mark it done or reopen it. An empty inbox offers a separate starting point with fictional items.

This first build is session-only. Quitting discards the inbox. It requests no system permissions and does not send messages or contact a model.

<img src="docs/inbox.png" alt="Pipit showing a sample proposal request and two other commitments" width="420">

## Verify

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo run --locked -- --scene inbox --snap target/inbox.png
```

The tests run without a window. The screenshot command renders a synthetic scene using the GPU. The Rune dependency and its platform patches must stay on the same upstream commit.
