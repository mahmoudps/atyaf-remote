# Atyaf Remote

The remote-support client of the taqat.space platform by Atyaf. Coworking spaces install it on their computers so
their technicians can reach them through the platform's own server.

Atyaf Remote is a modified version of [RustDesk](https://github.com/rustdesk/rustdesk) 1.5.4, published here under
the GNU Affero General Public License v3 (see [LICENCE](LICENCE) and [NOTICE](NOTICE)). It is not affiliated with
the RustDesk project. Upstream's README is kept in [docs/UPSTREAM-README.md](docs/UPSTREAM-README.md).

## Downloads

Each [release](https://github.com/mahmoudps/atyaf-remote/releases) carries:

- `AtyafRemote-x86_64.exe`: Windows x64 installer (unsigned).
- `AtyafRemote-aarch64.apk`: Android arm64.
- `SHA256SUMS`: SHA-256 of both files.

## Build

Builds run in GitHub Actions (`.github/workflows/build.yml`). See [AGENTS.md](AGENTS.md) for the inputs, the list of
changes against RustDesk and how to follow upstream.
