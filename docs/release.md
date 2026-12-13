# CI, native packages, and releases

FocusTime uses three GitHub Actions workflows: `ci.yml` validates pushes to `main` and pull requests targeting `main`; `build.yml` builds native packages and uploads run artifacts; `release.yml` validates a version tag, waits for validation and every native build, then publishes a GitHub Release. Ordinary pushes never publish a release.

## Build inputs

- Rust is pinned to 1.99.1 in `rust-toolchain.toml`. Cargo builds use `--locked` and the checked-in `Cargo.lock`.
- Rune, Rune Kit, and their Cargo patches use revision `a691157d73b52354b6d4e7e8c9fb604dd6a4f895`. Actions installs `rune-cli` from that revision. `rune check --pins-only` checks the dependency agreement in build jobs.
- Rune CLI provides `rune check` but no release packaging command at this revision. Actions builds with `cargo build --release --locked --bin focustime`; the scripts in `scripts/` create platform packages.
- SVG icons, Fluent translations, and SQL files are compiled into the executable with `include_str!`. The packages therefore contain the executable, installation metadata, and the platform icon, without source assets or databases.
- The existing `assets/logo/logo-icon.png` supplies the Linux desktop icon and Rune's Linux/Windows window icon; `logo-icon.ico` is compiled into the Windows executable by `build.rs` for Explorer. macOS packaging converts the PNG to `FocusTime.icns` and names it in `Info.plist`. The original artwork is unchanged. The Windows resource and macOS bundle paths are configured but await native-runner inspection; the Linux `.deb` icon payload and desktop entry were inspected locally.
- The release executable stores its SQLite database in the operating system's user application data directory. The ignored `.focustime-dev/` database belongs to debug development only. CI sets temporary `FOCUSTIME_DATA_HOME` and `XDG_CONFIG_HOME` paths for tests.

## Platforms and outputs

| Native runner | Package | Workflow artifact |
| --- | --- | --- |
| `ubuntu-latest`, x86_64 | `focustime-vVERSION-linux-x86_64.deb` | `focustime-linux-x86_64-vVERSION` |
| `windows-latest`, x86_64 | `focustime-vVERSION-windows-x86_64.zip` | `focustime-windows-x86_64-vVERSION` |
| `macos-latest`, Apple Silicon | `.app` inside `focustime-vVERSION-macos-aarch64.zip` and `.dmg` | `focustime-macos-aarch64-vVERSION` |
| `macos-15-intel`, x86_64 | `.app` inside `focustime-vVERSION-macos-x86_64.zip` and `.dmg` | `focustime-macos-x86_64-vVERSION` |

Each artifact is available in the workflow run for 14 days. A published GitHub Release carries the six package files. The macOS `.app` is inside each ZIP or DMG; no separate `.app` directory artifact is uploaded.

The Debian package installs `/usr/bin/focustime`, a desktop entry, the application icon, and the license. Its declared runtime libraries are `libc6`, `libgcc-s1`, `libxkbcommon0`, `libwayland-client0`, and `libx11-6`. A Linux desktop session and working graphics drivers are still required. The Windows ZIP is portable; extract it and run `focustime.exe`. The macOS packages are unsigned unless signing secrets are configured. macOS may require user approval to open an unsigned app. The pipelines do not produce an AppImage or Windows installer.

## Local verification

On Linux with the pinned toolchain, Rune CLI, and native build libraries installed:

```sh
cargo fmt --check
cargo check --locked
cargo test --locked
cargo clippy --all-targets --all-features --locked -- -D warnings
RUSTDOCFLAGS='-D missing_docs -D rustdoc::broken_intra_doc_links' cargo doc --no-deps --locked
rune check -- --locked
cargo build --release --locked --bin focustime
bash scripts/package-linux.sh 0.0.6
```

Use the current `Cargo.toml` version in place of `0.0.6`. GUI tests on a headless Linux machine need `xvfb-run -a cargo test --locked`. Native Windows and macOS packaging must be checked on their respective runners. `actionlint .github/workflows/*.yml` validates the workflow syntax when actionlint is installed.

## Publish a release

1. Set the intended three-part version in `Cargo.toml` and update `Cargo.lock` if necessary. Merge the version change to `main` after CI passes.
2. Create and push a matching tag, for example `git tag v0.1.0` and `git push origin v0.1.0`. The tag must point to the intended source revision.
3. The tag workflow checks that `vMAJOR.MINOR.PATCH` matches the Cargo package version, runs CI validation, and builds all four native targets. If any required job or package fails, publication does not run.
4. After all six files arrive, the workflow creates a draft release with generated notes, attaches the files, and publishes it. Inspect the release and download its packages from the repository's **Releases** page.

The publishing job alone receives `contents: write`; validation and native build jobs have read access. Release credentials are used only by the tag workflow, never by pull request jobs. A failed upload can leave a draft release for manual inspection; no package is intentionally published before all required builds succeed.

## Optional macOS signing and notarization

Without secrets, the macOS script builds unsigned ZIP and DMG packages. For Developer ID signing, configure all three repository Actions secrets:

- `MACOS_CERTIFICATE_P12_BASE64`: base64 encoding of a Developer ID Application `.p12` certificate.
- `MACOS_CERTIFICATE_PASSWORD`: password of that `.p12` file.
- `MACOS_SIGNING_IDENTITY`: certificate identity accepted by `codesign`.

To notarize, also configure all three App Store Connect API key secrets:

- `MACOS_NOTARY_KEY_BASE64`: base64 encoding of the `.p8` private key.
- `MACOS_NOTARY_KEY_ID`: key ID.
- `MACOS_NOTARY_ISSUER_ID`: issuer ID.

The tag workflow passes these secrets only to macOS package jobs. The script imports the certificate into a temporary keychain, signs the app, submits it with `notarytool`, and staples the result before packaging. Partial secret sets fail the package job instead of silently producing an unsigned package. Never store certificates, keys, or their encoded values in the repository. Signing and notarization are configured but have not been verified without real credentials.
