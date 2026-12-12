# Pipit

A Mac inbox for the things you promised and the replies you’re waiting for.

Pipit is designed to keep the original request next to each task, show what changed and let you decide when it’s done. A draft or an unrelated reply should never make a promise disappear.

## Development

The client uses Rust and [Rune](https://github.com/anomalyco/rune). Initial development targets macOS. Keep fixtures synthetic, keep private conversations out of logs and tests, and require explicit consent before reading from another app.
