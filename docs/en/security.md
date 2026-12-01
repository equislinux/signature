# Security

## Trust model

A valid signature proves that the holder of a private key signed the exact
payload. It does not prove who the holder is. Trust comes from comparing the
public key through a separate, trusted channel.

- `signature verify FILE --key trusted.pub` pins the expected public key.
- Without `--key`, the public key embedded in the signature is used and a warning
  is printed. This checks internal consistency only.
- The key ID and fingerprint help humans compare keys, but an attacker can
  generate keys with arbitrary IDs. Always compare the full fingerprint or use a
  trusted key file.

## What signatures guarantee

- With a pinned public key: the payload bytes match what that key signed.
- The signature covers raw bytes, not a parsed representation.
- The internal block is validated with a CRC, magic, version, algorithm, hash,
  and key ID before the Ed25519 check.
- Detached envelopes are parsed strictly: exact header, no duplicate or unknown
  fields, bounded size.

## What signatures do not guarantee

- Confidentiality. Signatures do not encrypt content.
- Anonymity, deniability, or plausible deniability.
- Trusted time. There is no timestamp or transparency log.
- Revocation. A key ID is not a revocation mechanism.
- Protection against a compromised machine, keylogger, malicious signer, or
  stolen private key.
- Undetectability. The internal block is visible and appended to the file.
- Survival through format rewriting. Editors, optimizers, upload services, and
  converters may strip or corrupt the block.

## Private key handling

- The 32-byte Ed25519 seed is encrypted with `age` and a passphrase before it is
  written.
- On Unix, private key files are written with mode 0600.
- The seed is zeroized after key construction and encryption. `SigningKey` is
  built with the `zeroize` feature.
- The passphrase is read from the terminal with `rpassword`; it is not accepted
  as a command-line argument or environment variable.
- Back up the private key and the passphrase separately. Losing either prevents
  signing.
- Use a strong, unique passphrase. `age` uses scrypt, but an offline attacker can
  still guess weak passphrases.

## Embedded signatures

- The default `sign` mode adds a visible 124-byte trailer to a copy of the file.
- The original file is not modified, and the signed copy preserves Unix mode
  bits.
- Appending a trailer may break strict formats. Use `--mode detached` when the
  consumer rejects trailing data.
- `sign` refuses a file that already contains an embedded signature.
- Appending data after the signature hides it from `verify`; this is a denial of
  verification, not a forgery.
- Removing the block is also a denial of verification. It cannot create a valid
  signature for modified bytes.

## Detached signatures

- The `.sig` file is text and can be inspected.
- It contains the public key, but that is not a trust anchor.
- A different valid signature over the same content can replace the sidecar, so
  pin the expected key.
- Use detached mode for strict formats, release artifacts, and workflows where a
  sidecar is acceptable.

## Messages

Messages are independent from signatures:

- They are encrypted with `age` and a password, providing confidentiality and
  ciphertext integrity.
- They do not authenticate the sender. Use a signature if authenticity matters.
- The container CRC detects accidental corruption, not malicious replacement.
- The generic `PMG1` trailer may break strict formats and is detectable.
- Keep a separate password for messages; do not reuse the signing key
  passphrase.

## Threats and mitigations

| Threat | Effect | Mitigation |
| --- | --- | --- |
| Payload modified | Verification fails | Ed25519 over BLAKE3 digest |
| Signature block modified | Verification or parsing fails | CRC and strict block validation |
| Public key replaced | Attacker signature verifies | Pin with `--key` |
| Key ID altered | Parse error | Recompute key ID from the public key |
| Signature stripped | No signature found | Keep a trusted copy; sidecar or embedded strategy |
| Trailing data appended | Embedded signature hidden | Verify the exact file; do not append data |
| Weak passphrase | Offline key recovery | Strong unique passphrase |
| Private key leaked | Forgery | File permissions, backups, hardware keys for high value |
| Strict parser rejects trailer | File unusable in that tool | Use detached mode |
| Editor rewrites file | Signature lost | Preserve the signed bytes; verify before use |
| Quantum adversary | Forgery of Ed25519 signatures | No PQC yet; plan hybrid signatures |

## Best practices

1. Generate a separate key per purpose or project.
2. Back up private keys and passphrases securely.
3. Pin public keys with `--key` in scripts and verification workflows.
4. Verify the fingerprint out of band before trusting a new key.
5. Use detached signatures for JSON, archives, media containers, and other
   strict formats.
6. Keep the original file and the signed copy.
7. Verify the signed copy itself, not the original, when using embedded mode.
8. Do not append data to a signed file.
9. Do not use messages as a substitute for signatures.
10. Keep dependencies updated and run `cargo audit` or equivalent checks when
    building releases.

## Known limitations

- No trust store or key discovery.
- No revocation, expiration, or rotation metadata.
- No timestamps or transparency log.
- No post-quantum signatures.
- No minisign, OpenSSH, OpenPGP, JWS, or COSE interoperability.
- No format-native signature chunks yet.
- No steganographic mode yet.
- No protection against a compromised signing host.
