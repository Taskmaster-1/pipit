# Reporting a security issue

[Send a private vulnerability report](https://github.com/Taskmaster-1/pipit/security/advisories/new) if Pinkywing reads text you did not select, exposes a message, loses access to saved data because of a defect, or behaves unexpectedly around macOS permissions.

Keep sensitive details out of public issues and pull requests. Include the following when available.

- The commit or app version, macOS version and whether you used the bundle or `cargo run`.
- A short reproduction using fictional messages and a description of what was exposed or changed.
- Whether local saving and Accessibility access were enabled. Omit account identifiers.

Never attach a real inbox snapshot, Keychain entry, actual conversation or unreviewed diagnostic dump. If the issue only occurs with real data, describe its shape and the observed behavior.

For ordinary bugs, use the [issue tracker](https://github.com/Taskmaster-1/pipit/issues/new/choose). See [Privacy](PRIVACY.md) for expected data handling and [Architecture](ARCHITECTURE.md) for the relevant components.
