# AGENTS.md: atyaf-remote

Single entry point for any agent working on this repository. Read it fully before changing anything.

## What this is

Atyaf Remote is the remote-support client of the taqat.space platform (owner decision D127, 2026-12-07): space
technicians install it on a coworking space's computers and connect to them through the platform's own RustDesk OSS
server at `remote.taqat.space` (hbbs + hbbr, ports 21115-21117). It is a fork of
[RustDesk](https://github.com/rustdesk/rustdesk) **1.5.4** (tag commit `244a2dc`), licensed **AGPL-3.0**, which is why
this repository is public. Everything a user sees carries Atyaf's identity; RustDesk keeps its credit in `NOTICE`,
the About page and the file version info.

- Owner decisions: no paid RustDesk Pro licence, no code-signing certificate (the Windows installer is unsigned),
  macOS skipped. Builds: Windows x64 installer and Android arm64 APK, both from GitHub Actions only.
- The platform side (install command, computer register, connect button) lives in `~/work/taqat.space`, never here.
- Upstream's own coding guide for this code base is `docs/UPSTREAM-AGENTS.md`; follow it for any change to `src/`,
  `libs/` or `flutter/`.

## Layout of the fork

- `libs/hbb_common/` is **vendored** with `git subtree` (squashed, upstream `rustdesk/hbb_common` at `4aa4ed2`, the
  1.5.4 submodule commit). It is a normal directory here, not a submodule.
- History: upstream history up to `1.5.4`, then our commits on `main`. Remote `upstream` fetches
  `rustdesk/rustdesk` `master` without tags.

## What we changed (keep this list current)

| Change | Where |
|---|---|
| `APP_NAME = "AtyafRemote"`: URI scheme `atyafremote://`, install folder, service, config folder, window and tray name | `libs/hbb_common/src/config.rs` |
| Default server `remote.taqat.space`; `RS_PUB_KEY` read at compile time, build fails unless it is the 44-character key | `libs/hbb_common/src/config.rs` |
| Update check never contacts RustDesk; no fallback to `admin.rustdesk.com` | `src/common.rs` |
| Contract test for the `--config` string the platform generates | `src/custom_server.rs` |
| Change ID works on the OSS server: its TCP `NOT_SUPPORT` counts as accepted, the service registers the id over UDP (a taken id falls back to a random one) | `src/ui_interface.rs` `check_id` |
| About pages, installer licence link: our source URL (`kAtyafRemoteSourceUrl`), no "Powered by RustDesk" link | `flutter/lib/` |
| Windows version info (Atyaf, «Atyaf Remote»), installer metadata | `flutter/windows/runner/`, `libs/portable/Cargo.toml` |
| Android label «Atyaf Remote», `applicationId co.atyaf.remote`, scheme `atyafremote` | `flutter/android/` |
| Icons from the Atyaf mark (`res/atyaf/atyaf-mark.svg`, regenerate with `res/atyaf/gen_icons.py`) | `res/`, `flutter/` |
| CI trimmed to `build.yml` (+ `bridge.yml`, `third-party-RustDeskTempTopMostWindow.yml`) | `.github/workflows/` |

The Kotlin package stays `com.carriez.flutter_hbb` (only the application id changed); JNI natives stay in `ffi.FFI`.

## Build

Builds run only in GitHub Actions (`.github/workflows/build.yml`); a local build needs vcpkg, Flutter 3.24.5 and the
NDK, which the forge does not carry.

- **Manual run:** `gh workflow run build.yml -R mahmoudps/atyaf-remote` uploads `AtyafRemote-x86_64.exe` and
  `AtyafRemote-aarch64.apk` as run artifacts.
- **Release:** push a tag `v*` (for example `v1.5.4-2`); the run creates a **draft** GitHub release with
  `AtyafRemote-x86_64.exe`, `AtyafRemote-aarch64.apk` and `SHA256SUMS`. Publish it only on the owner's yes:
  `gh release edit <tag> --draft=false -R mahmoudps/atyaf-remote`. The app's own version stays `1.5.4`.
- **Inputs:** repository variable `RS_PUB_KEY` (the content of hbbs's `id_ed25519.pub` on the production server;
  public, set with `gh variable set RS_PUB_KEY -R mahmoudps/atyaf-remote`). Without it the `check-key` job stops the
  run. Secrets `ANDROID_SIGNING_KEY` (base64 PKCS#12 keystore), `ANDROID_ALIAS`, `ANDROID_KEY_STORE_PASSWORD`,
  `ANDROID_KEY_PASSWORD`. The only other copy of the keystore and its password is in `.secrets/android/`
  (git-ignored, mode 700/600); losing both means Android users must uninstall before the next update.
- **Local:** `.env.example` lists the one build input (`RS_PUB_KEY`).

## Tests

The code base and its suite are upstream's. Our gate is the CI build: the `check-key` job, the compile-time
`RS_PUB_KEY` assertion, and `cargo test --lib custom_server` in the Windows job (pins the `--config` string format
taqat.space generates). There is no local lane: building needs the vcpkg and Flutter toolchains above.

## Rules

- Owner replies in Arabic; code, docs and commits in English.
- Never put a secret in a tracked file or a logged command line; `.secrets/` and `.env*` are git-ignored
  (`git check-ignore -v .secrets/x`).
- Keep the fork small: brand and configure, do not refactor upstream code. Every change goes in the table above.
- Upstream update: `git fetch upstream`, merge the new tag, then `git subtree pull --prefix=libs/hbb_common
  https://github.com/rustdesk/hbb_common <submodule commit of that tag> --squash`; re-run the build.
