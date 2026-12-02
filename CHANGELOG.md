# Changelog

## 0.1.0

- Renamed the project from `png-message` to `signature`.
- Added Ed25519 signatures with BLAKE3 content hashing.
- `sign` embeds a signature inside a copy of any file by default; detached
  signatures remain available with `--mode detached`.
- `verify` auto-detects an embedded signature, then falls back to a `.sig`
  sidecar.
- Added `keygen`, `sign`, and `verify` commands.
- Moved message tools under `message embed`, `message extract`, and
  `message png`.
- Added password-encrypted messages in any file type: `pmSG` chunk for PNG and a
  `PMG1` trailer for other files.
- Private keys are encrypted with `age` and a passphrase.
- Separated the signing structures into detached, internal, and embedded
  modules.
- Moved PNG command handlers under `src/formats/png/` and split shared prompts
  and limits into their own modules.
- Added complete English and Spanish documentation under `docs/`.
