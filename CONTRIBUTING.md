# Contributing to Pinkywing

For an ordinary bug or a feature idea, [open an issue](https://github.com/Taskmaster-1/pipit/issues/new/choose). For a privacy or security concern, use the [private reporting instructions](SECURITY.md).

## Start on a Mac

Use rustup and Xcode with the macOS 26 SDK or newer. The app bundle targets macOS 26. Rustup reads the compiler, Clippy and rustfmt versions from [rust-toolchain.toml](rust-toolchain.toml).

From a checkout of your fork, create a branch and run the baseline checks.

```sh
git switch -c fix/reminder-order
scripts/check
```

For a first change, pick one behavior and find the owning module in [ARCHITECTURE.md](ARCHITECTURE.md). For example, a reminder ordering change should cover both **I owe** and **Waiting** and verify that completing an item removes it from the due list.

## Choose a test path

| Change | How to verify it |
| --- | --- |
| Rust logic | Add a focused test next to the behavior. Run `cargo test --locked reminders` to filter by module. |
| Selection reading | Extend the fake fields in `native/SelectionTests.swift` and run `scripts/test-native`. No chat account or Accessibility grant is needed. |
| Window or notch | Use a [synthetic preview](README.md#verify). Check legibility, both list counts and the due state when relevant. |
| Swift helpers or packaging | Run `scripts/build-app`. It creates and verifies an ad hoc signed bundle in `target/`. |

The [macOS workflow](.github/workflows/ci.yml) runs `scripts/check` and `scripts/build-app`. Both commands leave the app closed. Use the default Cargo target directory for the bundle because the script assembles files from `target/`.

## Send a pull request

- Describe what someone can do differently after the change. Include a short reproduction for a bug.
- Run `scripts/check` and list any checks you could not perform. Mention the Mac model or display setup if it affects the result.
- Use fictional examples. Crop screenshots to a clean desktop and check menu bar items, names and message contents before sharing.
- Keep changes focused and explain any dependency or lockfile updates. Include updated instructions when a command or workflow changes.

Follow the [code of conduct](CODE_OF_CONDUCT.md). Coding assistants should also read [AGENTS.md](AGENTS.md).
