# Development

## Requirements

- Rust 1.88 or newer (edition 2024 plus the locked dependency set).
- Cargo.
- Optional: a C compiler for optimized dependencies.

## Build and test

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
cargo build --locked
cargo build --release --locked
```

The test suite covers key generation, key loading, encryption, detached
signatures, internal signature blocks, PNG parsing, and message trailers. Tests
use temporary directories and do not touch the repository.

## Project layout

| Path | Responsibility |
| --- | --- |
| `src/main.rs` | clap entry point and exit code mapping. |
| `src/cli/args.rs` | Command tree, options, and `SignMode`. |
| `src/cli/dispatch.rs` | Command dispatch and default output paths. |
| `src/commands/keygen.rs` | Key pair generation prompts and output. |
| `src/commands/sign.rs` | Internal and detached signing. |
| `src/commands/verify.rs` | Auto-detection and verification. |
| `src/commands/embed.rs` | Message embedding. |
| `src/commands/extract.rs` | Message extraction. |
| `src/commands/mod.rs` | Default output paths. |
| `src/signatures/detached/` | `envelope.rs`, `payload.rs`, `sign.rs`, `verify.rs`, tests. |
| `src/signatures/internal/` | `block.rs`, `payload.rs`, `sign.rs`, `verify.rs`, tests. |
| `src/signatures/embedded/` | Steganographic mode placeholder. |
| `src/keys/` | `file.rs` (formats/loading), `generate.rs`, `identity.rs`, tests. |
| `src/messages/` | Container dispatch and `PMG1` trailer. |
| `src/formats/png/` | PNG parser, `pmSG` chunk, command handlers, tests. |
| `src/prompt.rs` | Passphrase prompts. |
| `src/limits.rs` | Shared message and container limits. |
| `src/encryption.rs` | age passphrase encryption. |
| `src/io_util.rs` | Bounded reads, streaming BLAKE3, atomic writes. |

The library crate is named `signature_app` because `ed25519-dalek` depends on a
crate named `signature`. The binary and package are named `signature`.

## Data flow

### Signing

```text
FILE -> streaming BLAKE3 -> domain || digest -> Ed25519
     -> internal: copy FILE + SGB1 block + SGF1 footer
     -> detached: text envelope in FILE.sig
```

### Verification

```text
FILE -> embedded footer/block? -> hash payload -> Ed25519 verify_strict
     -> otherwise -> FILE.sig -> parse envelope -> hash FILE -> verify
```

### Messages

```text
FILE + TEXT/FILE -> age encrypt -> PNG pmSG chunk or PMG1 trailer -> output
```

## Conventions

- Sign raw bytes. Do not hash parsed text or decoded pixels unless a versioned
  format contract defines canonicalization.
- Use a distinct, versioned domain separator per mode.
- Stream large inputs. `io_util::hash_file` and `write_new_with` avoid loading
  the whole file.
- Use `persist_noclobber` for outputs. Commands must not overwrite files.
- Bound parser inputs and reject unknown versions, lengths, CRCs, duplicates,
  and malformed blocks.
- Use `verify_strict` for Ed25519.
- Zeroize secrets. Do not log keys or passphrases.
- Keep code comments out unless they are necessary; the project style is
  self-explanatory code and documentation in `docs/`.

## Adding a signature mode

1. Add a module under `src/signatures/` with a fixed, versioned format.
2. Choose a new domain separator; never reuse `file` or `internal`.
3. Define the payload boundary precisely: which bytes are signed and which are
   excluded.
4. Add strict parsing, bounds checks, CRC or equivalent validation, and key ID
   validation.
5. Refuse duplicate signatures and corrupted blocks.
6. Add unit tests for round-trip, tampering, wrong keys, truncation, and
   malformed data.
7. Wire the mode through `SignMode`, `commands/sign.rs`, and
   `commands/verify.rs`.
8. Update `README.md`, `CHANGELOG.md`, and both language docs.

## Adding a format handler

- Keep the generic trailer as a fallback for formats without a safe container.
- For a format-native container, define how the payload is reconstructed after
  removing the container.
- Test with the real consumer: image viewer, PDF reader, ZIP tool, shell,
  compiler, or interpreter.
- Document whether the signature survives common rewrite operations.
- Reject or warn when the format is known to reject trailing data.

## Versioning

- The package version is 0.1.0.
- On-disk formats use explicit version bytes and magic values.
- A breaking format change needs a new version and a migration path.
- Do not silently reinterpret an existing block or envelope.
- Update `CHANGELOG.md` and both docs directories for behavior changes.

## Documentation

- English: `docs/en/`.
- Spanish: `docs/es/`.
- Keep command examples runnable and consistent with `--help`.
- Update `docs/README.md` if the file structure changes.

## Release build

```bash
cargo build --release --locked
```

The release binary is `target/release/signature`. No packaging, installer, shell
completion, or man page is provided in this version.

## License

GPL-3.0-only. See `LICENSE`.
