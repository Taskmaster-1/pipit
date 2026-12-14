# Pinkywing

<img src="native/Pinkywing.svg" alt="Pinkywing’s pink bird" width="88">

**A little bird that remembers your promises.**

Turn a message into a commitment on your Mac. Pinkywing keeps the original request with the task, shows whose turn it is, and lets you check a reply before marking it done.

[Releases](https://github.com/Taskmaster-1/pipit/releases) · [Build on your Mac](#build-a-local-mac-app) · [Package a DMG](RELEASE.md)

[Watch the 36-second walkthrough](docs/pinkywing.mp4?raw=true) · [Watch the 17-second vertical cut](docs/pinkywing-vertical.mp4?raw=true)

[![Pinkywing on a clean Mac desktop with Noor’s request in the inbox and the expanded notch above it](docs/desktop.png)](docs/pinkywing.mp4?raw=true)

*The desktop is staged and all messages are fictional. The videos show an earlier preview.*

## The notch

The **number beside the camera** tells you how many commitments are open. Names and messages stay inside the inbox.

![The compact notch shows the pink bird and four open commitments](docs/notch-compact.png)

**Hover** to see the split between **I owe** and **Waiting**. Select either count to open its list. Click the bird to open the inbox.

![The expanded notch shows three commitments I owe and one I’m waiting for](docs/notch.png)

**When a reminder is due**, the count turns amber. Open the oldest due item, snooze it for one hour, or select **Mark done** and confirm. Moving away cancels confirmation.

![The expanded notch shows one reminder due in amber](docs/alert.png)

On displays without a camera cutout, the control floats below the menu bar. Closing the inbox keeps Pinkywing running. Use the bird in the menu bar to reopen the inbox, toggle focus mode to hide the notch or quit.

The bird follows the pointer inside the notch, settles to sleep after a short idle period, and reacts when you capture a selection, complete a commitment or have a reminder due.

## Development

Pinkywing is a Rust and [Rune](https://github.com/anomalyco/rune) app for macOS. The repository and Cargo package use the development name `pipit`.

Start with [Contributing](CONTRIBUTING.md) for setup and tests. [Architecture](ARCHITECTURE.md) traces a message through the app, and [AGENTS.md](AGENTS.md) covers work with coding assistants.

[Changelog](CHANGELOG.md) · [Privacy](PRIVACY.md) · [Report a vulnerability](SECURITY.md) · [Code of conduct](CODE_OF_CONDUCT.md) · [MIT license](LICENSE)

## First launch and settings

Choose a temporary inbox or encrypted local saving, or explore a temporary sample first. Click the bird in the window or choose **Settings** from the menu bar to select a light, dark or system theme, rose, mint or gold feathers, reduced motion, optional sounds, focus mode and quick capture. Settings are independent of local inbox saving.

<img src="docs/welcome.png" alt="Choose an inbox on first launch" width="270"> <img src="docs/settings.png" alt="Settings for the Mac and notch" width="270"> <img src="docs/dark.png" alt="The inbox in dark mode" width="270">

## Try the inbox

On a Mac with Xcode command line tools and rustup, run the following in the repository.

```sh
cargo run --locked
```

Choose **New** to enter a promise, the person and the original message. Use **Waiting** if the other person owes you a reply. Expand a row to review its source, mark it done or reopen it. An empty inbox offers a separate starting point with fictional items.

The inbox is temporary until you choose **Enable local saving**. Pinkywing doesn’t monitor the clipboard or send messages. The optional menu command below reads a selection on demand.

<img src="docs/inbox.png" alt="Pinkywing showing a sample proposal request and two other commitments" width="360">

Search within the current list by person, title, message, reply or app. Expand a commitment to edit its title, person or owner. A confirmed reply locks ownership until you reopen the item. **Delete** removes the item and its reminder. **Undo** restores the last deletion until you dismiss it, delete another item, leave the sample or quit.

## Local saving

Enabling local saving writes the current inbox and future changes to `~/Library/Application Support/Pinkywing/inbox.enc`. The snapshot includes names, original messages, source app, direction, titles, ownership, completion state, reminder times and confirmed replies. The app uses AES-256-GCM and stores the random key in macOS Keychain. Drafts and the sample inbox stay in memory. **Clear sample** discards the temporary example session, including changes made inside it.

The next normal launch restores the saved inbox. Keychain may ask for access again after rebuilding this development app. If the file is locked, unreadable or fails authentication, the app leaves it in place and offers a temporary session. An unsuccessful write shows a retry action. The file size limit is 16 MiB.

Choose **Stop saving** and then **Remove saved file** to remove the encrypted snapshot. Your current inbox remains available until you quit. The key stays in Keychain for future use. There is no cloud backup or key recovery service in the app.

## Use a selected chat message

In the bundled app, highlight a single message in Slack, WhatsApp or Apple Mail for Mac. While the chat is still in front, open the bird in the menu bar and choose **Use selected message…**. If permission is missing, choose **Request access…** and allow Accessibility in System Settings, then select the message and try again. Paste remains available without access.

For a global shortcut, choose **Toggle quick capture (⌥ Space)** in the menu bar. It starts off. Pressing Option Space runs the same selection command before opening Pinkywing, so the chat keeps focus during the read. If another app owns the shortcut, use the menu instead.

Pinkywing checks the front app, the owner of the focused element and whether the field is protected. It asks for the [selected text](https://developer.apple.com/documentation/applicationservices/kaxselectedtextattribute) only. Some chat views do not expose this attribute. There is no simulated copy, screenshot, background scan or automatic permission request. The helper rejects selections over 6,000 UTF-8 bytes. If you switch apps during a read, the result is discarded.

Verify the quote, choose **I received it** or **I sent it**, then review. The original quote and source app travel with the saved item. The command leaves existing drafts and the sample inbox alone.

<img src="docs/selection.png" alt="Choosing the direction of a selected message" width="360">

## Turn a message into a draft

Choose **From message**, set the direction, paste one message and choose **Review suggestion**. Check the title and the owner against the original. You can edit either, cancel or explicitly save. On an incoming request the reader owes the action. On an incoming promise the sender owes it. The opposite applies to sent messages.

The Rust client recognizes common English requests and promises. For other phrasing the bundled Mac build can ask Apple’s on-device model for an action excerpt and a classification. Only text found in the message can become a suggested title. This check cannot prove intent. The system can miss actions or misunderstand them. If no suggestion is available, you can type the title yourself. No automatic completion is enabled.

<img src="docs/review.png" alt="An incoming message with a suggested commitment ready for review" width="360">

## Check a reply against open commitments

In the sample inbox, choose **From message** and **I sent it**, then paste “I sent the updated quote with the new delivery dates.” Review the suggestion. The app shows Noor’s request and the possible reply together. **Mark done** links the reply, **Back** returns to the message, and **Create new** treats it as a new commitment. **Reopen** removes the link and keeps the original request.

Matching happens locally before drafting. English rules look for a completed action and matching objects, such as a quote or a report. A reply you sent can match **I owe**, and an incoming reply can match **Waiting**. The app requires a single candidate from the same source app. Manual entries and pasted messages have no app identity. It cannot verify attachments, sender identity or actual delivery. Check these before accepting.

If a message matches a single existing source after spacing and case are normalized, you can open that item or deliberately create a separate one. Matching includes completed items, so an old request doesn’t have to become a new task.

<img src="docs/reply.png" alt="The original quote request and a sent reply awaiting confirmation" width="360">

## Build a local Mac app

Use Xcode with the macOS 26 SDK and rustup. The generated bundle is ad hoc signed for development on this Mac.

```sh
scripts/build-app
open target/Pinkywing.app
```

Use `scripts/build-app --release` for an optimized build. Apple Intelligence must be available for the optional model. The plain `cargo run` build uses the local rules only. No message appears in command arguments, log statements or network requests.

For an Apple silicon preview, run `scripts/package --preview`. The [release guide](RELEASE.md) covers the disk image, GitHub prereleases, signing, notarization and optional automatic updates for signed builds.

## Today and follow-ups

**Today** opens a morning briefing or an evening summary from 5 PM. It lists open items, due reminders and how many you finished today. A waiting item suggests a follow-up after 48 hours or when its reminder is due. Pinkywing only knows about replies you confirm. Older saved items without a creation time need an explicit reminder.

Choose **More** on a commitment to review a local reply template and up to three related items with the same contact name and source. Names can overlap. Check the context before copying a draft to the system clipboard. Pinkywing never sends it.

<img src="docs/briefing.png" alt="The morning briefing lists open commitments and today’s totals" width="360">

## Reminders

Expand an open commitment and choose **Remind me**. Choose an hour from now, 9 AM tomorrow, or type a local date and time as `YYYY-MM-DD HH:MM`. Morning, afternoon, noon and evening in a phrase like “next Monday afternoon” suggest 9 AM, 2 PM, noon and 6 PM respectively. When a message includes a single weekday such as “by Friday,” Pinkywing can offer that morning’s exact date. It skips elapsed times and duplicate options. Confirm the date before choosing it, especially for an older message.

Due items rise to the top of their lists. An amber count appears in the notch. Click the notch or the due badge to review the oldest reminder, snooze it, clear it or mark the commitment done. Neither snoozing nor clearing resolves the commitment. Completing it cancels the reminder.

The timer runs while Pinkywing is running, even with the inbox closed. Notifications are optional. Enable local saving to restore scheduled reminders and see overdue items after relaunch.

<img src="docs/due.png" alt="An overdue commitment with snooze and clear options" width="360">

## Mac integrations

In the bundled app, **Settings** offers launch at login and generic reminder notifications. You can also opt into briefing prompts at 9 AM and 5 PM local time while the app is running. Focus mode suppresses those prompts and sounds. Check System Settings if macOS declines a request.

On an open commitment choose **More**. **Calendar** adds a 30-minute event at a future reminder time. **Reminders** adds a task to your default list. Both create a separate copy using the title and optional time. Subsequent edits do not sync. **Email** opens a draft in your default email app without a recipient. Export is unavailable in the sample inbox.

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
