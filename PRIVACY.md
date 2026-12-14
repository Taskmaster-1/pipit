# What Pinkywing keeps on your Mac

## Messages you choose

You can type a task or paste a message into the inbox. In the bundled app, **Use selected message…** or its optional Option Space shortcut asks macOS for the selected text in the frontmost Slack, WhatsApp or Apple Mail window. Pinkywing checks the source app and focused field, rejects protected fields and discards the result if the front app changes. A selection can contain up to 6,000 UTF-8 bytes.

The app asks for Accessibility permission only when you choose **Request access…**. Paste works without that permission. Pinkywing does not watch the clipboard, scan chat history, take screenshots of your conversations or send messages.

## Suggestions and reminders

Rust rules check messages locally. The bundled app may use Apple’s on-device model for an unclear request. Suggestions can be wrong. You choose whether to save a draft or associate a reply with a task.

Anyone looking at your display can see open counts and due status in the notch. Names, titles and messages appear in the inbox. Focus mode hides the notch without cancelling any reminders. Closing the inbox leaves the reminder timer running until you quit Pinkywing.

**Copy draft** places a suggested reply on your system clipboard. Other apps with clipboard access may see it.

## Actions outside Pinkywing

The Mac app requests notification access when you enable it. Notification text contains no titles, contacts or message text. Launch at login is optional.

Calendar export requests write access. Apple Reminders export requests full reminder access to create a reminder. The helper writes the chosen title and date to the default destination without fetching existing events or tasks. Email passes the suggested reply to your default mail app as an unsent draft. The receiving apps may sync these copies with your accounts. Removing a Pinkywing commitment does not remove those copies.

## Updates

The development preview has no update service. In signed distribution builds, **Check for Updates…** contacts GitHub for the release feed. Automatic checks and installation are optional. Update requests can reveal network and version information to the hosting service. The updater receives no commitments, selections or draft replies.

## Preferences

Pinkywing stores settings such as theme, feather color, sound, shortcut and focus mode in `preferences.json` under its Application Support directory. This file contains no commitments or messages. The local saving switch controls only the inbox.

## Local saving

| Your choice | What happens |
| --- | --- |
| Use a temporary inbox | Commitments remain in memory until you quit. Drafts and the sample inbox are excluded from saved snapshots. |
| Enable local saving | Pinkywing saves the current inbox and subsequent edits in `~/Library/Application Support/Pinkywing/inbox.enc`. The app stores the encryption key in macOS Keychain. |
| Stop saving → Remove saved file | Pinkywing removes the saved snapshot. The open inbox remains in memory until you quit. The Keychain entry remains for future use. |

The encrypted snapshot includes names, titles, original text, message direction, source app, ownership, creation and completion times, completion state, reminder times and confirmed replies. The app has no cloud backup or key recovery service. If a snapshot cannot be opened, Pinkywing leaves it in place and offers a temporary session.

Report unexpected access or disclosure [privately](SECURITY.md).
