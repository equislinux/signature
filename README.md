# png-message

<img src="logo.png" alt="Sobre con una tarjeta PNG y un candado rojo" width="128">

A local CLI for storing and reading encrypted messages in PNG images.

## Usage

```bash
cargo run --locked -- inspect image.png
cargo run --locked -- embed image.png message.txt with-message.png
cargo run --locked -- extract with-message.png
```

- `inspect` reports the image dimensions, checks chunk CRCs, and flags extra
  bytes after the PNG end marker. It also reports whether a `png-message`
  block is present.
- `embed` asks for a password and writes the encrypted message to a new PNG.
  It preserves the input image and refuses to overwrite an existing file.
- `extract` asks for the password and writes the recovered message to standard
  output.

## Scope

`embed` and `extract` support PNG files up to 64 MiB. Messages are limited to
64 KiB. Use `--help` for command syntax.

The message is encrypted with `age`. The presence of the message block is
visible, and image editors or sharing services may remove the block if they
rewrite the PNG. Keep the original encrypted PNG if you need to recover the
message later.

## Development

```bash
cargo test --locked
```

## License

Copyright © 2026 lnn882700-code

`png-message` is licensed under the GNU General Public License,
version 3 only. See [LICENSE](LICENSE) for the full text.
