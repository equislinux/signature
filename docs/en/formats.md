# Formats

This page describes the on-disk formats produced and consumed by `signature`
0.1.0. Formats are versioned; unknown versions are rejected.

## Summary

| Object | Container | Size |
| --- | --- | --- |
| Private key | Text header plus hex-encoded age ciphertext | Small, bounded to 64 KiB |
| Public key | Text header plus 32-byte key as hex | 89 bytes including newline |
| Detached signature | Text envelope | Usually about 300 bytes, bounded to 4 KiB |
| Embedded signature | 111-byte block plus 13-byte footer | 124 bytes |
| PNG message | Private `pmSG` chunk | Ciphertext plus 12-byte chunk overhead |
| Generic message | Ciphertext plus `PMG1` footer | Ciphertext plus 17 bytes |

## Algorithms and domain separation

- Signature algorithm: Ed25519 (RFC 8032).
- Content hash: BLAKE3.
- Key ID: first 8 bytes of BLAKE3(public key).
- Fingerprint: full BLAKE3(public key), hex encoded.
- Detached domain separator: `signature/v1/file\0`.
- Internal domain separator: `signature/v1/internal\0`.

The domain separator is prepended to the 32-byte digest before signing. The two
modes cannot be confused with each other.

## Key files

Private key file:

```text
signature-private-key-v1
<hex-encoded age ciphertext of the 32-byte Ed25519 seed>
```

The ciphertext is produced by `age` with a scrypt passphrase identity. On Unix
the file is written with mode 0600.

Public key file:

```text
signature-public-key-v1
<64 hex characters: the 32-byte public key>
```

Both files are parsed strictly: exact header, one payload line, no extra
non-empty lines, bounded to 64 KiB.

## Detached signature envelope

Text format:

```text
signature-v1
algorithm ed25519
hash blake3
key-id <16 hex characters>
public-key <64 hex characters>
signature <128 hex characters>
```

- `key-id` must equal BLAKE3(public-key)[0..8].
- Unknown fields, duplicate fields, unknown algorithms, and unknown hashes are
  rejected.
- The file is read with a 4 KiB limit.
- The signed message is `signature/v1/file\0 || BLAKE3(file)`.
- The envelope covers file content only; metadata is not signed.

## Embedded signature block

The default `sign` mode writes:

```text
payload bytes
SGB1 block (111 bytes)
SGF1 footer (13 bytes)
```

The payload is every byte before the block. The block and footer are excluded
from the signed payload.

### Block layout

| Offset | Length | Field |
| --- | --- | --- |
| 0 | 4 | `SGB1` magic |
| 4 | 1 | Version, currently 1 |
| 5 | 1 | Algorithm, 1 = Ed25519 |
| 6 | 1 | Hash, 1 = BLAKE3 |
| 7 | 8 | Key ID |
| 15 | 32 | Public key |
| 47 | 64 | Ed25519 signature |
| 111 | | End of block |

### Footer layout

| Offset | Length | Field |
| --- | --- | --- |
| 0 | 4 | `SGF1` magic |
| 4 | 1 | Version, currently 1 |
| 5 | 4 | Block length, big-endian, must be 111 |
| 9 | 4 | CRC32 of the block, big-endian |
| 13 | | End of footer |

Total overhead: 124 bytes.

### Verification

1. Read the last 13 bytes.
2. If the bytes do not start with `SGF1`, report that no embedded signature
   exists.
3. Validate the footer version and block length.
4. Read the 111-byte block and verify its CRC32.
5. Decode the block; validate magic, version, algorithm, hash, and key ID.
6. Hash the payload bytes before the block with BLAKE3.
7. Verify Ed25519 over `signature/v1/internal\0 || digest`.

A malformed footer or block is an error, not a fallback. Appending more data
after the footer hides the signature from `verify`. An existing embedded
signature is refused by `sign`.

### Compatibility

The trailer is universal but not format-aware. Strict parsers may reject a file
with trailing bytes. Use `--mode detached` for those files. Format-native
signature containers (PNG chunk, JPEG APPn, PDF incremental update, ZIP comment,
text comments) are planned.

## Message containers

Messages are encrypted with `age` and a password. They are separate from
signatures and do not establish who created them.

### PNG message chunk

PNG files use a private ancillary chunk:

- Chunk type: `pmSG`.
- Location: before `IEND`.
- Payload: age ciphertext.
- Chunk CRC: standard PNG CRC over type and data.
- Maximum ciphertext: 64 KiB plus age overhead.
- A file is refused if it already has a `pmSG` block or trailing data.

### Generic message trailer

Non-PNG files append:

```text
ciphertext
PMG1 (4 bytes)
version u8 (1)
ciphertext length u64, big-endian (8)
CRC32 of ciphertext, big-endian (4)
```

The footer is 17 bytes. Verification reads it from the end, validates the
version, bounds-checks the length, slices the ciphertext, and verifies the CRC.
A file without the `PMG1` magic yields "no message". A matching magic with an
invalid version, length, or CRC is an error. Embedding refuses a file that
already contains a message.

Strict formats may reject the trailer. The command prints a warning for non-PNG
outputs.

## Format support policy

- `src/formats/<format>/` is the home for format-native handlers. Today only PNG
  has one.
- Internal signatures currently use the generic `SGB1`/`SGF1` trailer for every
  file. No format-native signature container is implemented yet.
- Messages currently use the PNG `pmSG` chunk for PNG and the generic `PMG1`
  trailer for every other format.
- The generic trailer is the fallback. It works with arbitrary bytes but may
  break strict consumers such as JSON parsers, some ZIP tools, and media
  containers.
- When a format handler is added, define its payload boundary and keep the
  generic trailer as a fallback or reject the operation when no safe container
  exists. Do not assume every format can be modified safely.
- For signatures on strict formats, use `--mode detached`.

## Limits

| Item | Limit |
| --- | --- |
| Detached envelope | 4 KiB |
| Key file | 64 KiB |
| Detached/internal signing input | No fixed limit, streamed |
| Message | 64 KiB |
| Message container input | 64 MiB, read into memory |
| Embedded signature overhead | 124 bytes |
| PNG message chunk overhead | 12 bytes plus ciphertext |
| Generic message trailer overhead | 17 bytes plus ciphertext |

## Interoperability

The current formats are specific to `signature` 0.1.0. There is no import or
export for minisign, OpenSSH `sshsig`, OpenPGP, JWS, or COSE yet. The signature
primitive is standard Ed25519, but the envelope and internal block are custom.
