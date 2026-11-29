# png-message
A local CLI for storing and reading encrypted messages in PNG images.

## Inspect a PNG

```bash
cargo run -- inspect image.png
```

The `inspect` command prints the image dimensions, checks chunk CRCs, and reports whether any bytes follow the PNG end marker (`IEND`).
It opens the input file in read-only mode.
