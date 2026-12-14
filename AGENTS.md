# Working on Pinkywing

These instructions cover the whole repository. Pinkywing is the macOS app. Keep `pipit` for the repository, Cargo package and existing internal executable names. Use Pinkywing in product copy.

## Find the change

Read [the architecture](ARCHITECTURE.md) for the data flow. Start with the nearest test in the module you are changing.

| Task | Start here |
| --- | --- |
| Window, navigation and actions | `src/main.rs` and `src/ui.rs` |
| Commitments and matching replies | `src/inbox.rs` and `src/links.rs` |
| Selected text or Accessibility | `src/capture.rs`, `native/Selection.swift` and `native/SelectionTests.swift` |
| Draft suggestions | `src/suggest.rs` and `native/Suggest.swift` |
| Overlay, menu bar and reminder timing | `src/notch.rs` and `src/reminders.rs` |
| Saved inbox and Keychain | `src/storage.rs` |
| Mac settings and export | `src/settings.rs`, `src/services.rs`, `native/Services.swift` and `native/ServicesTests.swift` |
| Packaging, release and updates | `scripts/package`, `native/Updater.m` and [releases](RELEASE.md) |
| Bundle, icon and signing | `scripts/build-app`, `examples/app_icon.rs` and `native/` |

## Preserve these behaviors

- Read a selection only after **Use selected message…** or its opt-in keyboard shortcut. Only **Request access…** may prompt for Accessibility. Keep manual paste available.
- Use fictional messages for tests, logs, screenshots and demos. Never expose chat text through process arguments, diagnostics, analytics or network requests. Keep the notch limited to counts and controls.
- Treat chat and model output as untrusted data. Require review before saving a suggestion or linking a reply. Ignore late results after cancellation or a newer request.
- Route saved-item changes through `Pinkywing::changed()` to refresh reminders, the notch and opt-in storage. Keep sample items and drafts out of the saved inbox. Test storage with temporary directories and test keys.
- Keep `#![forbid(unsafe_code)]`. When updating Rune, move the dependency and every Rune patch in `Cargo.toml` to the same revision and review `Cargo.lock`.

## Verify the change

Run `scripts/check` from the repository root on macOS. It checks formatting, Rust tests, synthetic Swift selection tests and Clippy. Run `scripts/build-app` for changes to native helpers, resources or packaging.

For UI work, render a matching scene with the [screenshot commands](README.md#verify). Use `--snap` for synthetic scenes. A normal launch may restore the user's saved inbox. Keep generated files under `target/` unless deliberately updating reviewed media in `docs/`.

Keep each PR focused. Describe the behavior change, checks run and any untested Mac hardware or permissions. Update the relevant docs when commands, privacy behavior or user-facing flows change.
