# RICE: Rust Is Converting Everything

RICE converts images on your own machine. It is one small command, about 1.1 MB on Linux, and it never uses the network.

It converts between **JPEG, PNG and WebP** in every direction, one file or a whole folder tree at a time. Documents, ebooks and more are planned in [ROADMAP.md](ROADMAP.md).

## Install

You need [Rust](https://rustup.rs). From a copy of this repository:

```bash
cargo install --path crates/cli
```

## Use

```bash
# One file, saved next to the original as photo.png
rice convert photo.jpg --to png

# Choose the name, or the JPEG quality
rice convert photo.jpg --to png --output cover.png
rice convert logo.png --to jpeg --quality 80

# Several files, or a folder
rice convert a.jpg b.jpg ./photos --to webp --output ./converted

# A folder and everything beneath it, keeping its layout
rice convert ./albums --recursive --to webp --output ./converted
```

| Option | What it does |
| --- | --- |
| `--to <TYPE>` | `jpeg`, `png` or `webp`. Required |
| `-o`, `--output <PATH>` | A folder to save in, or a file name when converting one file. Missing folders are created |
| `-r`, `--recursive` | Include subfolders. Links to folders are not followed |
| `--force` | Replace output files that already exist |
| `--quality <N>` | JPEG quality from 1 to 100. The default is 90 |

`--output` is read as a folder if it already is one, ends in `/` or has no extension.

## What to expect

- **Your originals are safe.** RICE never replaces the file it is reading, and replaces other files only with `--force`. A failed conversion leaves no partial file.
- **Contents decide the type, not the name.** A PNG named `photo.jpg` is read as a PNG, with a warning.
- **One bad file does not stop a batch.** Failures are listed at the end, and the exit code is then 1. Wrong arguments exit with 2.
- **JPEG has no transparency,** so transparent areas become white.
- **WebP output is lossless.** It usually makes a PNG smaller and a JPEG photo larger.
- **Rotation and colour profiles are kept.** Other metadata, such as the date, camera and location, is not.
- **Animated PNG and WebP files are refused,** because only one frame would survive.

## Use it from Rust

The `rice-engine` crate does the work and has no command-line code.

```rust
use std::path::Path;

use rice_engine::{ConvertOptions, Error, convert};

fn main() -> Result<(), Error> {
    // The output's extension chooses the type.
    let options = ConvertOptions::default();
    convert(Path::new("photo.jpg"), Path::new("photo.png"), &options)
}
```

It also has `detect_file_type`, `detect_file_type_from_contents` and `FileType::can_convert_to`. Detection recognises PDF as well, though PDFs cannot be converted yet.

The API may still change. Build settings are not inherited, so copy `[profile.release]` from [Cargo.toml](Cargo.toml) if you want a small app too.

## Develop

| Path | Contents |
| --- | --- |
| `crates/engine` | `rice-engine`: detection, conversion and errors |
| `crates/cli` | `rice`: arguments, finding files and the summary |

CI runs these four checks:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo build --workspace
```

Release builds favour a small app over speed. Use `cargo build --release` for real photos, because debug builds are many times slower.

## License

[MIT](LICENSE)
