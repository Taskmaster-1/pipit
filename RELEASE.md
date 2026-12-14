# Shipping Pinkywing

## Developer preview

Build on Apple silicon with the macOS 26 SDK, rustup and Xcode. Start from a clean, pushed commit. Run these in order without switching branches or running a second build.

~~~sh
scripts/check
scripts/package --preview
~~~

Find the disk image and its SHA-256 checksum under **target/dist/Pinkywing-VERSION-preview-arm64/**. This is an ad hoc build for development. macOS may prevent a downloaded preview from launching. It contains no automatic updater. Use the [local build](README.md#build-a-local-mac-app) if needed.

Mount the image read-only and check the Applications shortcut and bundled app. Run the synthetic notch test and try the sample inbox. When ready, **scripts/draft-preview 1** uploads the verified image and checksum to a draft GitHub prerelease for the current commit. Increase the preview number each time. Review the target commit and both assets before publishing. Leave previews marked as prereleases to keep them out of the stable update feed.

## Test the updater build

**scripts/package --check-updater** verifies a temporary app with the pinned Sparkle framework, its license, the native menu and runtime library path. It makes no disk image, creates no keys and needs no Apple signing identity. The preview and ordinary build have no Sparkle dependency. The archive version and SHA-256 are pinned in [scripts/sparkle](scripts/sparkle).

## Signed distribution

Use a Mac with a Developer ID Application certificate and its private key, plus an existing [notarytool Keychain profile](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution). Keep credentials and private keys outside the repository, shell history and build logs.

1. Update the marketing version in Cargo.toml, Cargo.lock and native/Info.plist. Use a new marketing version for each stable release. Run the checks above.
2. Prepare the [Sparkle signing key](https://sparkle-project.org/documentation/) once on the release Mac. Run **scripts/sparkle target/release-sdk** with a fresh output path and use **target/release-sdk/bin/generate_keys**. Keep a secure backup. Use the same key for subsequent updates.
3. Set **DEVELOPER_ID** to the full certificate name, **NOTARY_PROFILE** to the profile name, **BUILD_NUMBER** to a positive integer larger than every prior build, and **SPARKLE_PUBLIC_KEY** to the existing public key printed by **target/release-sdk/bin/generate_keys -p**.
4. Run **scripts/package --signed**. The script checks the public key, signs nested binaries and the app with the hardened runtime, submits the app and DMG for notarization, staples their tickets and generates an EdDSA-signed update entry. A failure stops packaging.
5. Inspect the version, enclosure URL and signature in **appcast.xml**. Verify the disk image, test a fresh install on a separate Mac and test an upgrade from the prior signed version. Check manual updates, automatic update consent, declining updates and preserving the encrypted inbox.
6. Create a GitHub release draft with tag **vVERSION** at that exact commit. Attach the matching DMG, checksum and **appcast.xml** from the same output directory. The enclosure points at that tag. Publishing as the latest stable release makes its [update feed](https://github.com/Taskmaster-1/pipit/releases/latest/download/appcast.xml) available to installed copies. Confirm that all three assets are reachable before announcing it.

Never include a preview in the stable feed. An ad hoc build requires a manual switch to the first signed release.

## Product page

The [landing page](docs/index.html) uses relative paths, local images and two local videos. Open it directly or serve **docs/** locally. GitHub Pages can publish the **main** branch’s **/docs** directory after merge. Verify the releases link, video controls and all three notch states on a narrow and wide display.
