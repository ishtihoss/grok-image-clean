# grok-image-clean

Standalone **Rust** binary of Grok Build's user-attachment image normalizer.

Grok Build is Apache 2.0: [xai-org/grok-build](https://github.com/xai-org/grok-build).
This crate copies the encoder loop and ingest caps from:

- `crates/codegen/xai-grok-tools/src/util/image_compress.rs`
- `crates/codegen/xai-grok-shell/src/session/image_normalize.rs`

It does **not** modify PorkiCoder. `porkr1-capability.json` is the later MCP
tool shape: spawn this binary, parse `--json`.

It strips container metadata (EXIF / XMP / IPTC / C2PA) by decoding pixels and
writing a fresh JPEG or PNG. It does **not** remove hidden pixel watermarks.

## Caps (Grok Build ingest)

| Limit | Value |
|---|---|
| Max raw bytes | 1,500,000 ("1.4 MB" in Grok's notice) |
| Max side | 2000 px |
| Max pixels | 2,408,448 |
| JPEG qualities | 88, 80, 72, 64, 56, 48, 40, 32 |
| Filter | Catmull-Rom |
| Format | smaller of PNG vs JPEG |

Grok passthroughs files already under those caps (metadata kept). This CLI
**always re-encodes** unless you pass `--match-grok`.

## Build

```sh
cargo build --release
# binary: target/release/grok-image-clean
```

## Usage

```sh
./target/release/grok-image-clean photo.jpg
./target/release/grok-image-clean photo.jpg -o ~/Desktop/clean.jpg
./target/release/grok-image-clean photo.jpg --json
./target/release/grok-image-clean photo.jpg --match-grok
```

`--json` is the MCP-ready result:

```json
{
  "ok": true,
  "input": "photo.jpg",
  "output": "photo.clean.jpg",
  "mime": "image/jpeg",
  "original_bytes": 1558925,
  "output_bytes": 346482,
  "passthrough": false,
  "metadata_stripped": true
}
```

## Later porkr1 hookup

Do not edit `porkr1` from this repo. When you want the consult MCP tool:

1. Ship `target/release/grok-image-clean` next to the MCP server.
2. Add a tool named `clean_image` using `porkr1-capability.json`.
3. `spawn(binary, [inputPath, "-o", outputPath, "--json"])` and return stdout.
