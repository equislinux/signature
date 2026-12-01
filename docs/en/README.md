# signature

`signature` is a local command-line tool for embedding Ed25519 signatures inside
files. It also supports detached `.sig` files and password-encrypted messages as
secondary features.

- Version: 0.1.0
- License: GPL-3.0-only
- Repository: <https://github.com/equislinux/signature>
- Spanish documentation: [../es/README.md](../es/README.md)

## Quick start

```bash
cargo install --path . --locked
signature keygen
signature sign document.pdf
signature verify document.pdf.signed --key signature.pub
```

`sign` writes `document.pdf.signed` by default and leaves the original file
untouched. The signature is embedded in the new copy.

## Documentation

- [Installation](installation.md): requirements, building, installing, upgrading.
- [Usage](usage.md): all commands, options, workflows, and exit codes.
- [Formats](formats.md): key files, signature envelopes, internal blocks, and
  message containers.
- [Security](security.md): trust model, guarantees, limitations, and best
  practices.
- [Development](development.md): project layout, tests, review commands, and how
  to extend the tool.

## Current capabilities

| Feature | Status |
| --- | --- |
| Ed25519 key generation | Implemented |
| Embedded signatures in any file | Implemented, binary trailer |
| Detached `.sig` signatures | Implemented |
| Verify embedded signature | Implemented, auto-detected |
| Verify detached signature | Implemented, explicit or fallback |
| Password-encrypted messages in any file | Implemented, secondary |
| PNG message chunk | Implemented, legacy and message commands |
| Format-aware signature chunks (PNG/JPEG/PDF/ZIP) | Planned |
| Steganographic signatures | Planned |
| minisign/OpenSSH/OpenPGP interoperability | Planned |
| Timestamps, transparency logs, revocation | Not implemented |
| Post-quantum signatures | Not implemented |

## Design in one paragraph

The tool signs the raw bytes of a file with Ed25519 over a BLAKE3 digest. The
default `sign` mode appends a small binary signature block and footer to a copy
of the file, so the signature travels with the file without a sidecar. The
original bytes are the signed payload; the block and footer are excluded.
Verification reads the footer, validates the block, hashes only the original
payload, and verifies the signature. Detached mode stores the signature in a
separate text file. Messages are a separate feature that encrypts data with
`age` and a password and embeds it in a PNG chunk or a generic trailer.
