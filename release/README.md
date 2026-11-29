# Release the Cube CLI

The `cube-cli` crate produces the `cube` executable. Its
`crates/cube-cli/RELEASE_VERSION` sets the tag, `cube --version`, package
and installer names, Homebrew formula version and Debian package version.
The Cargo crate retains the workspace version used by the Play dependency
and its private protocol. Publishing the executable requires no SDK version
bump or SDK package publication.

## Build and publish

1. Set the stable CLI version in `crates/cube-cli/RELEASE_VERSION` and commit
   the change to main.
2. Run **Cube CLI distribution** on main to build and test the four platform
   packages. A manual run on main only stores Actions artifacts.
3. Tag that main revision `v<major>.<minor>.<patch>`. The tag runs the release
   workflow. It reuses a successful package run for that exact main revision
   when available. The release requires the same revision to pass CI, JavaScript
   SDK qualification, Play integration and documentation links. Run **Cube Play
   native integration** manually on main when a packaging-only commit falls
   outside its automatic path filter. CI includes Rustfmt, strict Clippy,
   locked workspace tests, native Python and the unchanged 80% Core line gate.
4. Follow the public channel run linked from the tag workflow. The tag queues
   the lifecycle jobs on main. This lets APT use the protected Pages
   environment while Homebrew and APT consume the same verified release.
   The channel run tests installation, upgrades and removal.

The archives are named `cube-<version>-<target>.tar.gz` for Linux amd64 and
both macOS targets and `cube-<version>-x86_64-pc-windows-msvc.zip` for
Windows x64. The MSI has the same Windows stem and the Debian package is
`cube_<version>_amd64.deb`. The tar, ZIP, MSI and Debian payloads include the
license and third-party notices. The release job writes a single `SHA256SUMS`
covering all six assets. The Linux archive and Debian package contain the same
executable built on Ubuntu 22.04. The validation matrix is in
[Installation](../docs/installation.md).

The workflow verifies a draft asset set before publishing the release. A retry
can complete the draft. If the release is already public, the workflow verifies
its assets and leaves their bytes intact. If a build or packaging change is
needed after a tag was attempted, commit the fix and advance the CLI version.
If an installation check fails after publication, use the workflow log to
isolate the failing channel and rerun the relevant jobs. If the current stable
release is already public, dispatch **Cube CLI distribution** on main with
that tag in the `release` input. This queues the same protected channel run
as a tag build and uses the existing assets.

## Channel permissions

The tag workflow's release job has write permission for Cube releases. The
`CUBE_TAP_DEPLOY_KEY` secret belongs to Cube release automation and has write
access only to the Homebrew tap. The generated formula fast-forwards its
`main` branch from verified release assets. The publication steps reject
updating channels from an older stable release.

The `CUBE_APT_SIGNING_KEY` secret contains the dedicated archive key. The
signing job verifies the configured public fingerprint before signing the
index and publishes the keyring beside the APT repository. The repository
keeps the current and previous package, allowing the matrix to verify an
upgrade. Cube repository administrators own the signing secret and the
public key in `release/apt`. Rotate the key before its expiration and publish
an updated client keyring and fingerprint with the rotation. The GitHub Pages
deployment uses the repository's Pages permission and an OIDC token.

The Windows executable and MSI have no Authenticode signature. No publisher
certificate is configured. The Windows jobs assert their `NotSigned` status
and the published ZIP and MSI hashes are covered by the asset manifest.

## Packaging tool evaluation

The evaluation used [cargo-dist 0.34.0](https://github.com/axodotdev/cargo-dist/releases/tag/v0.34.0)
and [cargo-deb 3.8.0](https://github.com/kornelski/cargo-deb/releases/tag/v3.8.0)
with the Cube checkout and pinned Rust toolchain.

In an isolated clone, `dist init -y --ci github --installer homebrew --installer msi`
initially generated the CI file and rejected MSI generation because the CLI
manifest had no authors. Adding authors and a homepage in that clone enabled
`dist generate`. Running `dist plan --tag v0.18.0 --output-format=json` then
planned `cube-cli` 0.18.0, Linux and macOS archives, a Windows ZIP and MSI, a
Homebrew formula and checksums. Its defaults included a Linux ARM build and
crate-named outputs. The plan had no Debian package or signed APT index. The
generated workflow would still need the exact Cube quality gates, asset
handoff and platform lifecycle jobs.

`cargo-deb --version` reported 3.8.0. Its `--no-build`, `--no-strip` and
`--target` options support handing off a prebuilt executable. It packages
the payload but leaves the signed index and its deployment to repository
tooling. We used those flags to produce an amd64 .deb from the Linux
workflow's prebuilt ELF and compared its extracted `/usr/bin/cube` with
that ELF byte for byte.

Cube uses its own tag workflow, [WiX 5.0.2](https://www.nuget.org/packages/wix/5.0.2)
for MSI, and Ubuntu's `dpkg-deb`, `apt-ftparchive` and GnuPG for the Debian
channel. That keeps the Linux archive and Debian package on one build and
one checksum manifest. The evaluated dist tooling is Apache-2.0 or MIT and
cargo-deb is MIT. Both are evaluation tools outside Cube's runtime
dependency tree. WiX, dpkg and GnuPG are build tools and do not become parts
of the shipped CLI.
