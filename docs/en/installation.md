# Installation

## Requirements

- Rust 1.88 or newer with Cargo. Edition 2024 needs 1.85, and the locked
  dependency set includes crates that require 1.88. Development uses Rust 1.100.
- Network access to crates.io for the first build, unless the dependencies are
  already cached.
- A C compiler is recommended for optimized dependencies; no runtime system
  libraries are required by the project itself.
- An interactive terminal for password prompts. Piping a password into stdin
  does not work with `rpassword`.

## Build from source

```bash
git clone https://github.com/equislinux/signature.git
cd signature
cargo build --release --locked
./target/release/signature --version
```

The binary is `target/release/signature`.

## Install with Cargo

From the repository root:

```bash
cargo install --path . --locked
```

Cargo installs the binary into the Cargo bin directory, normally
`~/.cargo/bin/signature`. Make sure that directory is in `PATH`.

Verify the installation:

```bash
signature --version
signature --help
```

The version should be `signature 0.1.0`.

## Upgrade

From an updated checkout:

```bash
git pull
cargo install --path . --locked --force
```

`--force` replaces the existing installed binary.

## Uninstall

```bash
cargo uninstall signature
```

If you built from source without installing, remove the `target/` directory or
the binary you copied elsewhere.

## Development checks

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
cargo build --locked
```

If `Cargo.lock` was updated after adding dependencies, run `cargo test` once and
then `cargo test --locked` to confirm the lockfile is consistent.

## Platform notes

- Linux is the tested platform.
- macOS and other Unix-like systems should work; Unix file modes (0600 private
  keys, preserved executable bits on signed copies) are applied there.
- Windows should compile, but Unix mode bits are not applied and terminal prompt
  behavior depends on the console. The tool does not manage Windows ACLs.

## Troubleshooting

### `signature: command not found`

Add the Cargo bin directory to `PATH`:

```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

Add that line to your shell profile if needed.

### Rust is too old

Update the toolchain:

```bash
rustup update stable
rustc --version
```

### `--locked` fails

The lockfile may be out of date after a dependency change. Run `cargo test`
without `--locked`, then confirm with `cargo test --locked`.

### Password prompt fails with `No such device or address`

The password prompt requires an interactive terminal. Run the command directly
instead of piping input:

```bash
signature keygen
signature sign document.pdf
```

### Key files already exist

`keygen` refuses to overwrite existing keys. Use a different name or directory:

```bash
signature keygen --name work --output-dir ~/.config/signature
```

### A strict format no longer opens after signing

The default embedded mode appends a trailer. Use detached mode instead:

```bash
signature sign document.pdf --mode detached
signature verify document.pdf --key signature.pub
```
