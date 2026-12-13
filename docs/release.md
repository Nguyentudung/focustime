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
4. After all six files arrive, the workflow creates a draft release with generated notes if the tag has no release. It uploads the packages with `gh release upload --clobber`, publishes the release, and verifies all six assets through the Release API. Inspect the release and download its packages from the repository's **Releases** page.

The publishing job alone receives `contents: write`; validation and native build jobs have read access. Release credentials are used only by the tag or explicit manual workflow, never by pull request jobs. A failed upload can leave a draft release for manual inspection; no package is intentionally published before all required builds succeed.

## Existing releases and asset verification

The publishing job checks whether the tag already has a GitHub Release. It reuses an existing release unchanged, or creates a draft release if none exists. Both paths upload the six verified packages with `gh release upload --clobber`; reruns replace matching filenames without creating a second release. After publication, the job queries the Release API and fails unless every expected asset is in the `uploaded` state with a nonzero size. This handles a release created manually before the package jobs finish and makes missing downloads visible as a failed job.

To rebuild and republish an existing tag, open **Actions → Release → Run workflow**, choose the branch containing the current workflow, and enter the exact tag (for example, `v0.1.0`) in the required **tag** input. The version check, CI validation, and all four native package jobs check out that tag's source. The publish job then uploads the rebuilt packages to the release for that same tag. The tag must exist and match the `Cargo.toml` version at that revision. A manual run does not create another tag, delete an existing release, or run for an ordinary untagged commit. Changes to this workflow must first be available on the branch selected for the manual run.

For v0.1.0, [run 49061091237](https://github.com/Nguyentudung/focustime/actions/runs/49061091237) reported successful builds for all four native targets, four uploaded workflow artifacts, a successful six-file download check, and a successful publishing step. The [v0.1.0 Release](https://github.com/Nguyentudung/focustime/releases/tag/v0.1.0) was published at 03:21 UTC, before the publishing job began at 03:49 UTC. The public Release API still listed **zero package assets** at 03:52 UTC; GitHub's page showed only its two automatically generated source archives. Public access to the job log and artifact ZIP contents was denied, so the precise `gh` output is not independently verified. No release or tag was deleted or recreated during this investigation.

To repair an existing release without rebuilding, an authorized maintainer can download the four retained workflow artifacts from that run, extract them into one `dist/` directory, confirm the six expected nonempty filenames listed above, and run `gh release upload v0.1.0 dist/focustime-v0.1.0-* --clobber`. Then query `gh api repos/Nguyentudung/focustime/releases/tags/v0.1.0` and confirm all six named assets have `state: uploaded` and `size > 0`. Do not treat the source ZIP and tarball shown by GitHub as package assets.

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
