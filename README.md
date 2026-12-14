<h1 align="center">
  <a name="pinkywing"></a>
  <img src="docs/pinkywing-banner.svg" width="100%" alt="Pinkywing — A little bird for big promises.">
</h1>

<p align="center">
  See <strong>what you owe</strong> and <strong>who you’re waiting for</strong> at a glance in your Mac’s notch.
</p>

<p align="center">
  <a href="#build-a-local-mac-app"><strong>Build on Mac</strong></a> ·
  <a href="docs/GUIDE.md">User guide</a> ·
  <a href="PRIVACY.md">Privacy</a>
</p>

<table>
  <tr>
    <th width="74.3%">Walkthrough · 36s</th>
    <th width="25.7%">Short · 17s</th>
  </tr>
  <tr>
    <td width="74.3%" valign="top">

https://github.com/user-attachments/assets/b3c8484a-1cbc-475a-ba94-f7b486241295

  </td>
  <td width="25.7%" valign="top">

https://github.com/user-attachments/assets/4b552a84-a3f1-4fbf-b509-b7ba06946206

  </td>
  </tr>
</table>

<p align="center"><sub>Fictional messages from an earlier build &nbsp; · &nbsp; <a href="docs/GUIDE.md#watch-the-demos">Watch one at a time</a></sub></p>

## From a request to a reply

> Could you send me the updated quote by Friday? Please include the new delivery dates.

1. **Save the request.** Paste Noor’s message, or select it in Slack, WhatsApp or Apple Mail and press <kbd>⌥</kbd> <kbd>Space</kbd> with quick capture enabled. Review the task and choose whose turn it is.
2. **Set a reminder.** Choose the suggested date for Friday morning. The original message stays with the task, so you’ll remember to include the new delivery dates.
3. **Check your reply.** Bring your sent reply back to Pinkywing. Review it alongside Noor’s request before you mark the task done.

<p align="center">
  <img src="docs/review.png" width="32%" alt="Review the suggested task and its owner">
  <img src="docs/due.png" width="32%" alt="Snooze or clear a due reminder">
  <img src="docs/reply.png" width="32%" alt="Compare the original message with your sent reply">
</p>

Try it with **Explore a sample inbox** on first launch. The [sample reply](docs/GUIDE.md#check-a-reply-against-open-commitments) is ready to paste.

## The notch

The bird keeps count. Names, messages and task titles stay inside the inbox.

**At rest** &nbsp; Four open commitments. The bird follows the pointer inside the notch and falls asleep when you leave.

![A pink bird and the number four on either side of the camera](docs/notch-compact.png)

**On hover** &nbsp; Pick **I owe** or **Waiting** to open that list. Click the bird for the inbox.

![The open count splits into three tasks I owe and one I’m waiting for](docs/notch.png)

**When due** &nbsp; Open the oldest reminder, snooze it for an hour or confirm **Mark done**.

![The bird turns gold and the notch shows actions for one due reminder](docs/alert.png)

On a display without a camera cutout, the bird floats below the menu bar. **Focus mode** hides it and quiets alerts while reminders keep running.

<details>
<summary><strong>See the full desktop</strong></summary>

![Pinkywing with the expanded notch and a sample commitment on a staged Mac desktop](docs/desktop.png)

</details>

## Plan your day

- **Today** shows a morning briefing and an evening summary. Items in **Waiting** suggest a follow-up after 48 hours or when a reminder is due.
- **More** brings up related commitments, a reply you can edit in Mail, and one-way exports to Calendar and Reminders.
- **Settings** lets you pick a theme and feather color, reduce motion, enable notifications or launch at login.

<p align="center">
  <img src="docs/briefing.png" width="32%" alt="The morning briefing with commitments and daily totals">
  <img src="docs/dark.png" width="32%" alt="An open commitment in dark mode">
  <img src="docs/settings.png" width="32%" alt="Settings for appearance, motion and optional Mac integrations">
</p>

**You choose what stays.** Start with a temporary inbox or save an encrypted copy on your Mac with its key in Keychain. Pinkywing reads selections on demand, processes suggestions locally and never sends a reply. [What Pinkywing can access](PRIVACY.md)

## Build a local Mac app

Use **Xcode with the macOS 26 SDK** and **rustup**. Run these commands from the repository root.

```sh
scripts/build-app
open target/Pinkywing.app
```

The development app is ad hoc signed. Use `scripts/build-app --release` for an optimized build or `scripts/package --preview` for an Apple silicon disk image. See the [release guide](RELEASE.md) for packaging and signed updates, or check [GitHub Releases](https://github.com/Taskmaster-1/pipit/releases) for available builds.

For a quick look, `cargo run --locked` uses the built-in English rules. The bundled app adds Mac integrations and can use Apple Intelligence for unclear messages when available.

## Verify

Run the same formatting, Rust tests, synthetic Swift checks and Clippy checks as the [macOS workflow](.github/workflows/ci.yml).

```sh
scripts/check
```

<details>
<summary><strong>Render sample screens and test the notch</strong></summary>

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

</details>

## Development

Pinkywing is built with Rust and [Rune](https://github.com/anomalyco/rune). The repository and Cargo package are named `pipit`.

[Contributing](CONTRIBUTING.md) · [Architecture](ARCHITECTURE.md) · [Agent guide](AGENTS.md) · [Changelog](CHANGELOG.md) · [Security](SECURITY.md) · [Code of conduct](CODE_OF_CONDUCT.md) · [MIT license](LICENSE)
