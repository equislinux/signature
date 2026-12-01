# Usage

## Concepts

- **Keys**: `keygen` creates an Ed25519 key pair. The private key is encrypted
  with a passphrase; the public key is shareable.
- **Signatures** cover the raw bytes of a file. The file type does not matter:
  text, source code, binaries, images, archives, or anything else.
- **Embedded signature**: the default `sign` mode appends a small block to a new
  copy of the file.
- **Detached signature**: `--mode detached` writes the signature to a separate
  `.sig` file.
- **Messages**: a secondary feature that encrypts data with a password and
  embeds it in a file. Messages are not signatures.

## Command overview

```text
signature keygen [--name NAME] [--output-dir DIR]
signature sign FILE [--key KEY] [--mode internal|detached] [--output PATH]
signature verify FILE [--signature SIG] [--key PUB]
signature message embed FILE (--message TEXT | --message-file PATH) --output OUT
signature message extract FILE
signature message png inspect FILE
signature message png embed IMAGE MESSAGE OUTPUT
signature message png extract IMAGE
```

Use `signature --help` and `signature <command> --help` for the complete option
list.

## Keys

### Generate a key pair

```bash
signature keygen
```

Creates, in the current directory:

- `signature.key`: private key encrypted with `age` using a passphrase.
- `signature.pub`: public key.

The command asks for the passphrase twice and refuses empty or mismatched
passphrases. It never overwrites existing key files.

Choose a different name or directory:

```bash
signature keygen --name work --output-dir ~/.config/signature
```

`--output-dir` must already exist. `--name` must not contain path separators.

The output includes:

- **Key ID**: first 8 bytes of BLAKE3(public key), 16 hex characters.
- **Fingerprint**: full BLAKE3(public key), 64 hex characters.

The key ID is a lookup aid, not a security guarantee.

### Private key files

Private key material is encrypted before it is written. On Unix the file mode is
0600. Back up the private key and its passphrase; losing either prevents
signing. Never share `signature.key`.

## Signing

### Embedded mode (default)

```bash
signature sign document.pdf
```

Creates `document.pdf.signed`. The original `document.pdf` is not modified. The
new copy contains the original bytes followed by a 124-byte signature block and
footer. The signature covers the original bytes only.

Choose a different output:

```bash
signature sign document.pdf --output signed/document.pdf
```

The output path must not already exist. The command refuses to overwrite files.

Use this mode for:

- text and source files;
- executables and scripts (Unix mode bits are preserved on the copy);
- PNG, PDF, and other files when the receiving tool tolerates trailing data.

If the file already contains an embedded signature, `sign` refuses. Sign a fresh
copy or use detached mode.

### Detached mode

```bash
signature sign document.pdf --mode detached
```

Creates `document.pdf.sig`, a text signature file. The original file is not
modified. Use this mode for strict formats that reject trailing bytes, or when
you want to keep the signature separate.

The default private key is `signature.key` in the current directory. Use
`--key` to select another:

```bash
signature sign document.pdf --key ~/.config/signature/work.key
```

## Verification

### Auto-detection

```bash
signature verify document.pdf.signed
```

`verify` first looks for an embedded signature block at the end of the file. If
found, it verifies the payload. If not found, it looks for `FILE.sig` next to the
file and verifies that sidecar.

On success it prints:

```text
Signature valid (embedded).
Key ID:      <16 hex characters>
Fingerprint: <64 hex characters>
```

or `Signature valid (detached).` for a sidecar.

### Pin a trusted public key

```bash
signature verify document.pdf.signed --key signature.pub
```

If the signature was made by a different key, verification fails. Without
`--key`, the public key embedded in the signature is used and a warning is
printed. An embedded key proves internal consistency, not the identity of the
signer.

### Force a detached signature

```bash
signature verify document.pdf --signature signatures/document.pdf.sig --key signature.pub
```

`--signature` disables embedded auto-detection.

### Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Command succeeded and the signature is valid. |
| 1 | Runtime error, missing file, invalid signature, or wrong key. |
| 2 | Invalid command-line usage (handled by clap). |

## Messages (secondary)

Messages encrypt data with `age` and a password. They do not authenticate the
sender. Use signatures when you need authenticity.

### Embed a message

Inline text:

```bash
signature message embed notes.txt --message "texto confidencial" --output notes.msg
```

Message from a file:

```bash
signature message embed notes.txt --message-file message.txt --output notes.msg
```

- `--message` and `--message-file` are mutually exclusive and exactly one is
  required.
- `--output` is required.
- The output must not already exist.
- The input must not already contain a message.
- The command asks for the password twice.
- The message is limited to 64 KiB; the container is limited to 64 MiB.

PNG files use the private `pmSG` chunk. Other files append a `PMG1` trailer. The
command prints a warning for non-PNG output because strict formats may reject
trailing data.

### Extract a message

```bash
signature message extract notes.msg
```

The decrypted bytes are written to standard output without an added newline. The
command asks for the password. It detects PNG by signature and uses the `pmSG`
chunk; other files use the `PMG1` trailer.

### Legacy PNG commands

```bash
signature message png inspect image.png
signature message png embed image.png message.txt with-message.png
signature message png extract with-message.png
```

- `inspect` reports dimensions, trailing data, and whether a `pmSG` message block
  is present.
- `embed` is PNG-only and reads the message from a file.
- `extract` is PNG-only.

These commands are kept for compatibility. Prefer `message embed` and
`message extract` for new work.

## Common workflows

### Sign and verify a script

```bash
signature keygen
signature sign deploy.sh
signature verify deploy.sh.signed --key signature.pub
```

The executable bit is preserved on the signed copy. Run the signed copy only
after verification.

### Sign a strict format

```bash
signature sign config.json --mode detached
signature verify config.json --key signature.pub
```

Use detached mode for JSON, some ZIP consumers, media containers, or any tool
that rejects trailing bytes.

### Sign a PDF

```bash
signature sign report.pdf
signature verify report.pdf.signed --key signature.pub
```

PDF readers usually tolerate trailing data, but some optimizers or upload
services rewrite the file. Keep the original and the signed copy.

### Message in a PNG

```bash
signature message embed picture.png --message "nota" --output picture.msg.png
signature message png inspect picture.msg.png
signature message extract picture.msg.png
```

### Message in any file

```bash
signature message embed notes.txt --message-file message.txt --output notes.msg
signature message extract notes.msg
```

The output may not open in strict parsers because of the appended trailer.

### Verify with a pinned key

```bash
signature verify document.pdf.signed --key trusted.pub
```

Use this in scripts and release checks. Without the pin, a warning is printed and
the exit code still indicates a valid signature relative to the embedded key.

## Behavior and limits

- Signing and verification stream the file; there is no fixed size limit.
- Internal signatures add 124 bytes to the output copy.
- Message commands read up to 64 MiB into memory and accept messages up to
  64 KiB.
- Outputs are created atomically and never overwrite existing paths.
- Embedded signatures are detected only at the end of the file. Appending data
  after the signature hides it from `verify`.
- The tool does not implement a trust store, revocation, timestamps, or
  transparency logs.
