# Install Cube

Install the `cube` command from a package or build it from source. The Python
and Rust interfaces are installed separately.

## CLI

| Platform | Architecture | Package |
| --- | --- | --- |
| macOS 26 | Apple Silicon and Intel | Homebrew or `.tar.gz` |
| Ubuntu 24.04 | x86-64 | Homebrew, `.tar.gz`, `.deb` or APT |
| Ubuntu 22.04 and Debian 12 or 13 | x86-64 | `.tar.gz`, `.deb` or APT |
| Windows (validated on Server 2025) | x86-64 | Portable ZIP or MSI |

The Linux binary uses glibc and libgcc. The packages contain the executable,
the Apache-2.0 license and third-party notices. Each versioned set has a
`SHA256SUMS` file and a linked validation run on its
[GitHub Releases page](https://github.com/cubearc/cube/releases).

### Homebrew

On macOS or Ubuntu 24.04 with [Homebrew](https://brew.sh/) configured, install
the `cube` formula from the [CubeArc tap](https://github.com/cubearc/homebrew-tap).
The formula selects the platform archive and verifies its SHA-256.

```sh
brew install cubearc/tap/cube
cube --version
```

Use `brew update` and `brew upgrade cubearc/tap/cube` to update. Run
`brew uninstall cubearc/tap/cube` to remove Cube.

### Linux and macOS archives

Choose a version on [GitHub Releases](https://github.com/cubearc/cube/releases).
Set the target to `x86_64-unknown-linux-gnu` on Linux,
`aarch64-apple-darwin` on Apple Silicon or `x86_64-apple-darwin` on Intel macOS.

```sh
version=0.18.1
target=x86_64-unknown-linux-gnu
asset="cube-$version-$target.tar.gz"
base="https://github.com/cubearc/cube/releases/download/v$version"
scratch=$(mktemp -d)
(
  cd "$scratch" || exit 1
  curl -fSLO "$base/$asset" && curl -fSLO "$base/SHA256SUMS" || exit 1
  if [ "$(uname -s)" = Darwin ]; then
    grep -F "  $asset" SHA256SUMS | shasum -a 256 -c -
  else
    grep -F "  $asset" SHA256SUMS | sha256sum -c -
  fi &&
    tar -xzf "$asset" &&
    mkdir -p "$HOME/.local/bin" "$HOME/.local/share/cube" &&
    install -m 0755 cube "$HOME/.local/bin/cube" &&
    install -m 0644 LICENSE THIRD_PARTY_NOTICES "$HOME/.local/share/cube/"
)
rm -rf "$scratch"
"$HOME/.local/bin/cube" --version
```

Add `$HOME/.local/bin` to your shell's `PATH`. To upgrade, repeat the
installation with the selected version. To remove it, delete
`$HOME/.local/bin/cube` and the two notice files in `$HOME/.local/share/cube`.

### Windows

Download the ZIP or MSI and `SHA256SUMS` for the same version. Check the
asset in PowerShell before opening it. The MSI and the Windows executable are
unsigned. Their Authenticode status is `NotSigned`, so Windows can report an
unknown publisher. The release SHA-256 verifies the download against the asset
manifest. It does not establish Authenticode trust.

```powershell
$Version = '0.18.1'
$Asset = "cube-$Version-x86_64-pc-windows-msvc.msi"
$Base = "https://github.com/cubearc/cube/releases/download/v$Version"
Invoke-WebRequest "$Base/$Asset" -OutFile $Asset
Invoke-WebRequest "$Base/SHA256SUMS" -OutFile SHA256SUMS
$Hash = (Get-Content SHA256SUMS |
    Where-Object { $_.EndsWith("  $Asset") }).Split(' ')[0]
if ((Get-FileHash $Asset -Algorithm SHA256).Hash -ne $Hash) {
    throw "Cube package checksum mismatch"
}
```

For the MSI, run `msiexec.exe /i $Asset` as an administrator. Open a new
PowerShell window and run `cube --version`. To upgrade, verify and install
the newer MSI in the same way. To remove Cube and its `PATH` entry, uninstall
**Cube CLI** from **Installed apps**, or run `msiexec.exe /x $Asset` with the
installed version's verified MSI.

For the portable version, use `.zip` in `$Asset`, verify it as above, then run:

```powershell
$CubeDir = Join-Path $env:LOCALAPPDATA 'CubePortable'
Expand-Archive $Asset $CubeDir -Force
& "$CubeDir/cube.exe" --version
```

To upgrade, verify the new ZIP and extract it into the same directory. To
remove the portable copy, delete that directory.

### Debian and Ubuntu

Use the [signed APT repository](https://cubearc.github.io/cube/apt/dists/stable/InRelease)
for automatic package updates. Install `curl` and `gpg` first. The dedicated
archive signing key has fingerprint
`88ECA4CE59C1180C105ACCB68CDFAB94F8BE7A94`. The `Signed-By` option limits trust
in that key to this repository.

```sh
key=$(mktemp)
curl -fsSL https://cubearc.github.io/cube/apt/cubearc-archive-keyring.gpg -o "$key"
fingerprint=$(gpg --show-keys --with-colons "$key" | awk -F: '$1 == "fpr" { print $10; exit }')
if [ "$fingerprint" = 88ECA4CE59C1180C105ACCB68CDFAB94F8BE7A94 ]; then
  sudo install -d -m 0755 /etc/apt/keyrings
  sudo install -m 0644 "$key" /etc/apt/keyrings/cubearc.gpg
  echo 'deb [arch=amd64 signed-by=/etc/apt/keyrings/cubearc.gpg] https://cubearc.github.io/cube/apt stable main' |
    sudo tee /etc/apt/sources.list.d/cubearc.list >/dev/null
  sudo apt-get update && sudo apt-get install cube
else
  printf '%s
' 'Unexpected CubeArc key fingerprint' >&2
fi
rm -f "$key"
cube --version
```

Use `sudo apt-get update` followed by `sudo apt-get install --only-upgrade cube`
to upgrade. Run `sudo apt-get remove cube` to uninstall. To stop using the
repository, remove `/etc/apt/sources.list.d/cubearc.list` and
`/etc/apt/keyrings/cubearc.gpg`, then run `sudo apt-get update`.

You can instead download a versioned `cube_<version>_amd64.deb` and
`SHA256SUMS` from [GitHub Releases](https://github.com/cubearc/cube/releases),
verify the matching hash with `sha256sum -c`, then run
`sudo apt-get install ./cube_<version>_amd64.deb`. Repeat with a newer verified
file to upgrade. The `cube` package installs `/usr/bin/cube` with the same
version number as the release tag and requires `libc6` 2.35 or later and `libgcc-s1`.

### Build from source

Use Git, a C linker and [rustup](https://rustup.rs/). The checkout pins a stable
Rust release and its components in [rust-toolchain.toml](../rust-toolchain.toml);
rustup installs them automatically. This keeps compiler-owned Unicode tables and
canonical known answers reproducible across native and WebAssembly builds.
On Windows, use the Visual Studio C++ build tools.
The resulting binary follows the source revision you checked out.

```sh
git clone https://github.com/cubearc/cube.git
cd cube
cargo install --path crates/cube-cli --locked
cube --version
```

Keep Cargo's binary directory (normally `$HOME/.cargo/bin`) on `PATH`.
To run from the checkout without installing, use
`cargo run -p cube-cli -- --version` and substitute
`cargo run -p cube-cli --` for `cube` in the examples.

Continue with [your first operation](getting-started.md).

## Python

Python 3.10+ is also required. From the Cube repository root:

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install --upgrade pip
python -m pip install .
```

On Windows, create and activate the environment in PowerShell instead:

```powershell
py -m venv .venv
.\.venv\Scripts\Activate.ps1
```

Then use the same `python -m pip` commands. The distribution is named
`cubearc-cube`; import it as `cube`.

```python
import cube

assert cube.base64_decode("SGVsbG8=") == b"Hello"
```

See [Python types and errors](interfaces/python.md) and
[Contributing](../CONTRIBUTING.md#setup) for editable development.

## Rust

Use the [Rust interface](interfaces/rust.md) for a local path dependency and
the generated API reference. Core is not assumed to be published on crates.io.
