# png-message
A local CLI for storing and reading encrypted messages in PNG images.

## Inspect a PNG

```bash
cargo run -- inspect image.png
```

The `inspect` command reads the PNG header and prints the image dimensions.
It opens the input file in read-only mode.
