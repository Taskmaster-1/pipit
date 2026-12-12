# Pinkywing

<img src="native/Pinkywing.svg" alt="A pink bird on a deep green background" width="88">

A little bird that remembers your promises.

Pinkywing keeps requests beside the original messages, separates what you owe from what you’re waiting for, and lets you decide when it’s done. The repository and Cargo project retain the development name `pipit`.

## Development

The client uses Rust and [Rune](https://github.com/anomalyco/rune). Initial development targets macOS. Keep fixtures synthetic, keep private conversations out of logs and tests, and require explicit consent before reading from another app.

## Try the inbox

On a Mac with Xcode command line tools and rustup, run the following in the repository.

```sh
cargo run --locked
```

Choose **New** to enter a promise, the person and the original message. Use **Waiting** if the other person owes you a reply. Expand a row to review its source, mark it done or reopen it. An empty inbox offers a separate starting point with fictional items.

The inbox is temporary until you choose **Enable local saving**. Pinkywing doesn’t monitor the clipboard or send messages. The optional menu command below reads a selection on demand.

## Local saving

Enabling local saving writes the current inbox and future changes to `~/Library/Application Support/Pinkywing/inbox.enc`. The snapshot includes names, original messages, source app, direction, titles, ownership, completion state, reminder times and confirmed replies. The app uses AES-256-GCM and stores the random key in macOS Keychain. Drafts and the sample inbox stay in memory. **Clear sample** discards the temporary example session, including changes made inside it.

The next normal launch restores the saved inbox. Keychain may ask for access again after rebuilding this development app. If the file is locked, unreadable or fails authentication, the app leaves it in place and offers a temporary session. An unsuccessful write shows a retry action. The file size limit is 16 MiB.

Choose **Stop saving** and then **Remove saved file** to remove the encrypted snapshot. Your current inbox remains available until you quit. The key stays in Keychain for future use. There is no cloud backup or key recovery service in the app.

## Use a selected chat message

In the bundled app, highlight a single message in Slack or WhatsApp for Mac. While the chat is still in front, open the bird in the menu bar and choose **Use selected message…**. If permission is missing, choose **Request access…** and allow Accessibility in System Settings, then select the message and try again. Paste remains available without access.

Pinkywing checks the front app, the owner of the focused element and whether the field is protected. It asks for the [selected text](https://developer.apple.com/documentation/applicationservices/kaxselectedtextattribute) only. Some chat views do not expose this attribute. There is no simulated copy, screenshot, background scan or automatic permission request. The helper rejects selections over 6,000 UTF-8 bytes. If you switch apps during a read, the result is discarded.

Verify the quote, choose **I received it** or **I sent it**, then review. The original quote and source app travel with the saved item. The command leaves existing drafts and the sample inbox alone.

<img src="docs/selection.png" alt="Choosing the direction of a selected message" width="360">

## Turn a message into a draft

Choose **From message**, set the direction, paste one message and choose **Review suggestion**. Check the title and the owner against the original. You can edit either, cancel or explicitly save. On an incoming request the reader owes the action. On an incoming promise the sender owes it. The opposite applies to sent messages.

The Rust client recognizes common English requests and promises. For other phrasing the bundled Mac build can ask Apple’s on-device model for an action excerpt and a classification. Only text found in the message can become a suggested title. This check cannot prove intent. The system can miss actions or misunderstand them. If no suggestion is available, you can type the title yourself. No automatic completion is enabled.

## Check a reply against open commitments

In the sample inbox, choose **From message** and **I sent it**, then paste “I sent the updated quote with the new delivery dates.” Review the suggestion. The app shows Noor’s request and the possible reply together. **Mark done** links the reply, **Back** returns to the message, and **Create new** treats it as a new commitment. **Reopen** removes the link and keeps the original request.

Matching happens locally before drafting. English rules look for a completed action and matching objects, such as a quote or a report. A reply you sent can match **I owe**, and an incoming reply can match **Waiting**. The app requires a single candidate from the same source app. Manual entries and pasted messages have no app identity. It cannot verify attachments, sender identity or actual delivery. Check these before accepting.

If a message matches a single existing source after spacing and case are normalized, you can open that item or deliberately create a separate one. Matching includes completed items, so an old request doesn’t have to become a new task.

<img src="docs/reply.png" alt="The original quote request and a sent reply awaiting confirmation" width="360">

### Build a local Mac app

Use Xcode with the macOS 26 SDK and rustup. The generated bundle is ad hoc signed for development on this Mac.

```sh
scripts/build-app
open target/Pinkywing.app
```

Use `scripts/build-app --release` for an optimized build. Apple Intelligence must be available for the optional model. The plain `cargo run` build uses the local rules only. No message appears in command arguments, log statements or network requests.

<img src="docs/inbox.png" alt="Pinkywing showing a sample proposal request and two other commitments" width="360">
<img src="docs/review.png" alt="An incoming message with a suggested commitment ready for review" width="360">

## The notch

The small bird and number beside the camera show your total open commitments. Hover for the split between **I owe** and **Waiting**. Click anywhere on the notch to return to the inbox. Names, titles and messages stay inside the window. On displays without a cutout the control floats below the menu bar.

Closing the window keeps Pinkywing running. Use the bird in the menu bar to reopen the inbox, toggle the notch or quit.

<img src="docs/notch.png" alt="Expanded notch showing counts for both lists" width="438">

## Reminders

Expand an open commitment and choose **Remind me**. Choose an hour from now or 9 AM tomorrow in local time. When a message includes a single weekday such as “by Friday,” Pinkywing can offer that morning’s exact date. It skips elapsed times and duplicate options. Confirm the date before choosing it, especially for an older message.

Due items rise to the top of their lists. An amber count appears in the notch. Click the notch or the due badge to review the oldest reminder, snooze it, clear it or mark the commitment done. Neither snoozing nor clearing resolves the commitment. Completing it cancels the reminder.

The timer runs while Pinkywing is running, even with the inbox closed. There are no system notifications. Enable local saving to restore scheduled reminders and see overdue items after relaunch.

<img src="docs/due.png" alt="An overdue commitment with snooze and clear options" width="360">
<img src="docs/alert.png" alt="An amber due indicator in the notch" width="360">

## Verify

```sh
cargo fmt --check
cargo test --locked
scripts/test-native
cargo clippy --locked --all-targets -- -D warnings
cargo run --locked -- --scene inbox --snap target/inbox.png
```

The tests run without a window. The screenshot command renders a synthetic scene using the GPU. The Rune dependency and its platform patches must stay on the same upstream commit.

Run `cargo run --locked -- --snap target/notch.png --scene peek --scale 2` to render the expanded notch with example counts. For a live Mac smoke test, `cargo run --locked -- --smoke-notch` shows the menu and notch for about three seconds, checks that a synthetic reminder reaches the overlay without an open inbox, prints the status and cutout size, and quits.
