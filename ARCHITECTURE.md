# How Pinkywing works

Pinkywing runs as a Rust process with a Rune inbox window and a separate notch overlay. The bundled app includes Swift helpers. [The build script](scripts/build-app) compiles them into `Pinkywing.app/Contents/MacOS` alongside the main executable.

## From message to commitment

1. **Intake.** [The inbox UI](src/ui.rs) accepts a manual commitment or pasted message. The menu bar also offers selection capture. [The Rust caller](src/capture.rs) launches `pinkywing-capture --selection` and validates the JSON response. [The Swift reader](native/Selection.swift) checks the front app, permission, focused field and process identity before accepting selected text. Permission requests use a separate command.
2. **Review.** [The matching rules](src/links.rs) check for a repeated message first. A possible completion must match a single open item in the appropriate list and source channel. A sent reply can resolve **I owe**. A received reply can resolve **Waiting**. A user confirms the match.
3. **Draft.** When there is no match, [the suggestion code](src/suggest.rs) checks English rules. For eligible messages with no explicit rule, the bundle can send text over stdin to [the on-device helper](native/Suggest.swift). Rust checks the excerpt against the message and determines ownership from the direction. The user can edit the draft even when extraction fails.
4. **Commit.** [The app state](src/main.rs) holds transient messages and drafts separately from [the inbox](src/inbox.rs). Worker results return through a Rune app handle. Request identifiers prevent late results from replacing the current review.

## One change, three effects

After an item changes, `Pinkywing::changed()` calls `sync_notch()` and attempts a save when local saving is enabled outside the sample session.

- [The reminder timer](src/reminders.rs) receives the next future alarm. It can update the display while the inbox window is closed. Completion clears the reminder. Reopening also clears a confirmed reply.
- [The overlay](src/notch.rs) receives counts for the two open lists and due reminders. It derives its position from the primary screen and updates on display changes. Selecting a due reminder preserves an in-progress draft.
- [The store](src/storage.rs) locks the directory's lock file and writes an authenticated snapshot through a temporary file. A failed restore leaves the original in place. A failed save keeps the in-memory changes available for retry.

## Mac services

[The service bridge](src/services.rs) uses a separate [Swift executable](native/Services.swift) for login registration, generic notifications and user-requested exports. Titles and drafts travel over stdin. The helper returns status codes. Export operates on one item and does not import the contents of a calendar or reminders list.

## Test boundaries

Rune interaction tests in [main.rs](src/main.rs) use synthetic state and named UI elements. [Selection tests](native/SelectionTests.swift) inject fake front apps and fields. Storage tests use temporary directories and a test key. The [preview scenes](README.md#verify) render sample data without the normal startup restore.

The full app bundle is needed for the native helper paths. A successful bundle build verifies assembly and signing. It does not exercise live Accessibility, Apple Intelligence or physical display geometry.
