# Pinkywing

<img src="native/Pinkywing.svg" alt="Pinkywing’s pink bird" width="88">

**A little bird that remembers your promises.**

Turn a message into a commitment on your Mac. Pinkywing keeps the original request with the task, shows whose turn it is, and lets you check a reply before marking it done.

[Releases](https://github.com/Taskmaster-1/pipit/releases) · [Build on your Mac](#build-a-local-mac-app) · [Package a DMG](RELEASE.md)

[Watch the 36-second walkthrough](docs/pinkywing.mp4?raw=true) · [Watch the 17-second vertical cut](docs/pinkywing-vertical.mp4?raw=true)

[![Pinkywing on a clean Mac desktop with Noor’s request in the inbox and the expanded notch above it](docs/desktop.png)](docs/pinkywing.mp4?raw=true)

*The desktop is staged and all messages are fictional. The videos show an earlier preview.*

## Try Pinkywing

Open the sample inbox to try the walkthrough with fictional messages. See the [user guide](docs/GUIDE.md) for selection, review, reminders and settings.

## The notch

The **number beside the camera** tells you how many commitments are open. Names and messages stay inside the inbox.

![The compact notch shows the pink bird and four open commitments](docs/notch-compact.png)

**Hover** to see the split between **I owe** and **Waiting**. Select either count to open its list. Click the bird to open the inbox.

![The expanded notch shows three commitments I owe and one I’m waiting for](docs/notch.png)

**When a reminder is due**, the count turns amber. Open the oldest due item, snooze it for one hour, or select **Mark done** and confirm. Moving away cancels confirmation.

![The expanded notch shows one reminder due in amber](docs/alert.png)

On displays without a camera cutout, the control floats below the menu bar. Closing the inbox keeps Pinkywing running. Use the bird in the menu bar to reopen the inbox, toggle focus mode to hide the notch or quit.

The bird follows the pointer inside the notch, settles to sleep after a short idle period, and reacts when you capture a selection, complete a commitment or have a reminder due.

## Build a local Mac app

Use Xcode with the macOS 26 SDK and rustup. The generated bundle is ad hoc signed for development on this Mac.

```sh
scripts/build-app
open target/Pinkywing.app
```

Use `scripts/build-app --release` for an optimized build. Apple Intelligence must be available for the optional model. The plain `cargo run` build uses the local rules only. No message appears in command arguments, log statements or network requests.

For an Apple silicon preview, run `scripts/package --preview`. The [release guide](RELEASE.md) covers the disk image, GitHub prereleases, signing, notarization and optional automatic updates for signed builds.

## Development

Pinkywing is a Rust and [Rune](https://github.com/anomalyco/rune) app for macOS. The repository and Cargo package use the development name `pipit`.

Start with [Contributing](CONTRIBUTING.md) for setup and tests. [Architecture](ARCHITECTURE.md) traces a message through the app, and [AGENTS.md](AGENTS.md) covers work with coding assistants.

[Changelog](CHANGELOG.md) · [Privacy](PRIVACY.md) · [Report a vulnerability](SECURITY.md) · [Code of conduct](CODE_OF_CONDUCT.md) · [MIT license](LICENSE)

## Verify

On a Mac with rustup and Xcode, run the same formatting, Rust tests, Swift selection tests and Clippy checks as the [macOS workflow](.github/workflows/ci.yml).

```sh
scripts/check
```

The tests run without a window. To capture a synthetic inbox with the GPU, run this command.

```sh
cargo run --locked -- --scene inbox --snap target/inbox.png
```

Render each notch state on a transparent background with sample counts.

```sh
for scene in notch peek alert; do
  cargo run --locked -- --scene "$scene" --scale 2 --snap "target/$scene.png"
done
```

For a live Mac smoke test, `cargo run --locked -- --smoke-notch` shows the menu and notch for about three seconds, checks that a synthetic reminder reaches the overlay without an open inbox, prints the status and cutout size, and quits.
