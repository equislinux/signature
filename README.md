# signature

A local CLI for embedding Ed25519 signatures inside files and for storing
encrypted messages in files.

## Documentation

- [English](docs/en/README.md)
- [Español](docs/es/README.md)

## Usage

```bash
cargo run --locked -- keygen
cargo run --locked -- sign document.pdf
cargo run --locked -- verify document.pdf.signed --key signature.pub

cargo run --locked -- sign document.pdf --mode detached
cargo run --locked -- verify document.pdf --key signature.pub

cargo run --locked -- message embed document.pdf --message "texto" --output with-message.pdf
cargo run --locked -- message embed document.pdf --message-file message.txt --output with-message.pdf
cargo run --locked -- message extract with-message.pdf

cargo run --locked -- message png inspect image.png
cargo run --locked -- message png embed image.png message.txt with-message.png
cargo run --locked -- message png extract with-message.png
```

- `keygen` creates `signature.key` (passphrase-protected) and `signature.pub`.
  Use `--name` and `--output-dir` to change the file name and location.
- `sign` reads the raw bytes of any file and embeds the signature in a new copy
  (`FILE.signed` by default). The original file is not modified. The signature
  covers the original bytes; the appended block is excluded from the hash.
- `sign --mode detached` writes a text signature to `FILE.sig` instead.
- `verify` checks an embedded signature first, then falls back to `FILE.sig`.
  Use `--signature` to force a detached signature. Pass `--key signature.pub` to
  pin the signer; without it the public key embedded in the signature is used
  and a warning is printed.
- `message` holds the secondary features: password-encrypted messages embedded
  in any file. PNG uses the private `pmSG` chunk; other files append a `PMG1`
  trailer. `message png` keeps the older PNG-only interface.

## Signature formats

Detached signatures are text files with the following fields:

```text
signature-v1
algorithm ed25519
hash blake3
key-id <16 hex characters>
public-key <64 hex characters>
signature <128 hex characters>
```

Embedded signatures append a fixed block and footer to the file:

```text
payload
SGB1 | version | algorithm | hash | key-id | public-key | signature
SGF1 | version | block-length | crc32
```

The signed payload is the file bytes before the block. The internal signature
uses the domain separator `signature/v1/internal\0`; detached signatures use
`signature/v1/file\0`. The block and footer are 124 bytes total. Appending a
trailer may not be accepted by strict file formats; use detached mode for those.

## Message containers

- PNG: private `pmSG` chunk before `IEND`, with the encrypted payload.
- Other files: encrypted payload followed by a `PMG1` footer containing the
  version, payload length, and CRC32. Strict formats may reject trailing data;
  `message embed` prints a warning for non-PNG files.

Messages are limited to 64 KiB; `message embed` and `message extract` support
containers up to 64 MiB and read them into memory. Signing and verification
stream the file and have no fixed size limit. Embedding a message changes the
output file, so a detached signature over the original file no longer verifies.

## Scope

Embedded and detached signatures are implemented. Steganographic embedded
signatures are planned under `src/signatures/embedded`.

## Development

```bash
cargo test --locked
```

## License

Copyright © 2026 lnn882700-code

`signature` is licensed under the GNU General Public License,
version 3 only. See [LICENSE](LICENSE) for the full text.
