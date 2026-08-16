# RICE - Rust Is Converting Everything

**RICE** is a fast, local-first file and media conversion tool written in Rust.

The goal of RICE is to provide a single, extensible conversion platform that can be used through both a **CLI** and a **desktop GUI**, supporting everything from simple image conversions to more complex document and ebook transformations.
This is a long term project I have not properly decided when to stop development of this software. RICE is meant to be part of a Rust ecosystem I'm making for myself.

---

## Project Status

RICE is currently in early development.

The project is being built incrementally with a focus on:

* Test-driven feature development
* Clean modular architecture
* Local/offline processing
* Cross-platform support
* Extensibility for new file formats and conversion engines

---

## Planned Features

### Image Conversion
These will be the first features to be implemented.

Planned formats:

* [ ] JPEG → PNG
* [ ] PNG → JPEG
* [ ] WebP ↔ PNG/JPEG
* [ ] BMP ↔ PNG/JPEG
* [ ] TIFF support
* [ ] GIF support
* [ ] Image resizing
* [ ] Image compression
* [ ] Image quality controls
* [ ] Metadata preservation
* [ ] Batch image conversion

---

### Document Conversion

Planned conversions:

* [ ] TXT → PDF
* [ ] Markdown → PDF
* [ ] HTML → PDF
* [ ] DOCX → PDF
* [ ] PDF → DOCX
* [ ] PPTX → PDF
* [ ] XLSX → PDF
* [ ] Markdown ↔ DOCX
* [ ] HTML ↔ DOCX

---

### PDF
Planned features:

* [ ] PDF generation
* [ ] PDF → images
* [ ] Images → PDF
* [ ] PDF → DOCX
* [ ] PDF → TXT
* [ ] PDF → HTML
* [ ] PDF merging
* [ ] PDF splitting
* [ ] PDF page extraction
* [ ] PDF compression
* [ ] PDF metadata handling
* [ ] PDF password/encryption support
* [ ] OCR-enabled PDFs

---

### Ebook Conversion
Planned formats:

* [ ] EPUB
* [ ] MOBI
* [ ] AZW/AZW3
* [ ] PDF
* [ ] HTML
* [ ] TXT

Planned conversions:

* [ ] EPUB → PDF
* [ ] PDF → EPUB
* [ ] EPUB → MOBI
* [ ] MOBI → EPUB
* [ ] MOBI → PDF
* [ ] EPUB → TXT
* [ ] Ebook metadata extraction
* [ ] Ebook metadata editing
* [ ] Cover extraction
* [ ] Chapter extraction

---

# CLI

RICE will provide a full command-line interface for fast and scriptable conversions.

Example:

```bash
rice image photo.jpg photo.png
```

Planned commands:

```bash
rice image input.jpg output.png

rice document report.docx report.pdf

rice ebook book.epub book.pdf

rice convert input.jpg --to png

rice batch ./images --to webp

rice info document.pdf

rice formats
```

Planned CLI features:

* [ ] Single-file conversion
* [ ] Batch conversion
* [ ] Recursive directory conversion
* [ ] Progress indicators
* [ ] Conversion statistics
* [ ] Verbose logging
* [ ] Quiet mode
* [ ] Configuration files
* [ ] Format discovery
* [ ] Automatic output naming
* [ ] Overwrite protection
* [ ] Dry-run mode
* [ ] Shell completions
* [ ] Pipeline support
* [ ] Watch directories

---

# Desktop GUI

RICE will eventually provide a cross-platform desktop application though CLI will be the main focus.

---

# Batch Processing

RICE will be designed to handle multiple files efficiently.

Example:

```bash
rice batch ./photos --to webp
```

Planned features:

* [ ] Multiple input files
* [ ] Directory traversal
* [ ] Recursive processing
* [ ] Parallel conversion
* [ ] Job queues
* [ ] Progress tracking
* [ ] Failed-job handling
* [ ] Retry support
* [ ] Cancellation
* [ ] Conversion summaries

Example:

```text
Processing 150 files...

[████████████████░░░░] 82%

Completed: 123
Failed:     2
Remaining:  25
```

---

# File Detection

RICE will use multiple methods to determine file types.

Planned detection capabilities:

* [x] File extension detection
* [x] Magic-byte detection
* [ ] MIME type detection
* [ ] Extension/content mismatch detection
* [ ] Corrupted file detection
* [ ] Format validation

For example:

```text
photo.jpg
Extension: JPEG
Content:   PNG

Warning:
File extension does not match detected file type.
```

This allows RICE to avoid blindly trusting file extensions.

---

# Conversion Engine

The core of RICE will be a reusable Rust conversion engine.


APIs will be updated later

---

# Converter Architecture

Converters will be modular rather than putting every format into one large implementation.

Conceptually:

```text
Converter
├── ImageConverter
│   ├── JPEG
│   ├── PNG
│   └── WebP
│
├── DocumentConverter
│   ├── PDF
│   ├── DOCX
│   └── HTML
│
└── EbookConverter
    ├── EPUB
    ├── MOBI
    └── AZW3
```

The goal is to make adding a new format possible without modifying unrelated converters.

---

# OCR

Long-term OCR capabilities:

* [ ] Image → text
* [ ] Scanned PDF → searchable PDF
* [ ] PDF → text
* [ ] OCR language selection
* [ ] Batch OCR
* [ ] OCR confidence reporting
* [ ] Layout-aware text extraction

---

# Metadata

RICE will attempt to preserve metadata whenever the target format supports it.

Potential metadata:

* EXIF
* IPTC
* XMP
* PDF metadata
* Ebook metadata
* Author
* Title
* Creation date
* Copyright
* Keywords

---

# Configuration

RICE will support user-configurable defaults.

Potential configuration:

```toml
[conversion]
overwrite = false
preserve_metadata = true

[images]
quality = 90

[output]
directory = "~/Downloads"
```

Planned features:

* [ ] Configuration file
* [ ] Global defaults
* [ ] Format-specific settings
* [ ] Conversion presets
* [ ] Environment variables
* [ ] CLI overrides

---

# Performance

RICE is being built in Rust with performance and resource usage in mind.

Planned optimizations:

* [ ] Streaming file processing
* [ ] Parallel conversions
* [ ] Memory-efficient format detection
* [ ] Zero-copy processing where practical
* [ ] Efficient job scheduling
* [ ] Hardware acceleration where beneficial
* [ ] Large-file support

A major design goal is to avoid loading unnecessarily large files entirely into memory when only a small portion of the file is required.

---

# Cross-Platform Support

Target platforms:

* [ ] Linux
* [ ] Windows

The CLI should be usable independently of the GUI.

The desktop GUI will use the same underlying Rust conversion engine.

---

# Security

Since RICE will process arbitrary user-provided files, security will be an important part of the architecture.

Planned features:

* [ ] Safe temporary-file handling
* [ ] Path validation
* [ ] Controlled external process execution
* [ ] Resource limits
* [ ] Malformed file handling
* [ ] Safe cleanup of temporary files
* [ ] No unnecessary network access

RICE is intended to be **local-first and offline by default**.

---

# Testing

RICE will follow a test-driven development approach.

Every significant feature should include tests.

Testing will include:

* [ ] Unit tests
* [ ] Integration tests
* [ ] Converter tests
* [ ] File-format detection tests
* [ ] Error handling tests
* [ ] CLI tests
* [ ] GUI integration tests
* [ ] Regression tests
* [ ] Large-file tests
* [ ] Cross-platform testing

The CI pipeline will automatically run:

```bash
cargo fmt
cargo clippy
cargo test
cargo build
```

---

# Technology Stack

## Core

* **Rust**
* Cargo
* Cargo Workspaces

## CLI

* `clap`
* `indicatif`
* `tracing`

## Conversion Engine

* Rust standard library
* `image`
* format-specific Rust crates where appropriate

## GUI

* Tauri
* Web-based frontend

## Documents / eBooks

Potential integrations:

* Pandoc
* LibreOffice

## OCR

Potential integration:

* Tesseract

---

# Project Structure

The planned structure is approximately:

```text
rice-converter/
├── .github/
│   └── workflows/
│       └── ci.yml
│
├── crates/
│   ├── engine/
│   │   └── src/
│   │
│   ├── cli/
│   │   └── src/
│   │
│   └── gui/
│       └── src/
│
├── docs/
├── tests/
├── Cargo.toml
├── rust-toolchain.toml
├── rustfmt.toml
└── README.md
```

The architecture may evolve as new requirements are discovered.

---

# Development Roadmap

### Phase 1 — Foundation

* [x] Rust workspace
* [x] CLI crate
* [x] Conversion engine crate
* [x] Git repository
* [x] CI
* [x] File extension detection
* [x] Basic magic-byte detection
* [ ] Robust file detection
* [ ] Error system

### Phase 2 — Image Conversion

* [ ] JPEG ↔ PNG
* [ ] WebP support
* [ ] BMP support
* [ ] TIFF support
* [ ] GIF support
* [ ] Image resizing
* [ ] Compression
* [ ] Metadata

### Phase 3 — CLI

* [ ] `rice convert`
* [ ] Batch conversion
* [ ] Progress reporting
* [ ] Configuration
* [ ] Shell completions
* [ ] Conversion history

### Phase 4 — Documents

* [ ] TXT
* [ ] Markdown
* [ ] HTML
* [ ] PDF
* [ ] DOCX
* [ ] PPTX
* [ ] XLSX
* [ ] Pandoc integration
* [ ] LibreOffice integration

### Phase 5 — Desktop GUI

* [ ] Tauri application
* [ ] Drag and drop
* [ ] Conversion queue
* [ ] Progress tracking
* [ ] Settings
* [ ] Conversion history

### Phase 6 — eBooks

* [ ] EPUB
* [ ] MOBI
* [ ] AZW/AZW3
* [ ] Ebook metadata
* [ ] EPUB → PDF
* [ ] MOBI → PDF
* [ ] MOBI → EPUB

### Phase 7 — Advanced Features

* [ ] OCR
* [ ] PDF manipulation
* [ ] Advanced metadata handling
* [ ] Performance optimizations
* [ ] Sandboxing
* [ ] Cross-platform releases

---

# Design Principles

RICE will follow a few core principles:

### Local First

Conversions should happen locally whenever possible.

### Modular

Adding a new converter should not require rewriting the engine.

### Testable

Every important feature should have automated tests.

### Safe

Malformed or untrusted files should not be allowed to crash the application or compromise the host system.

### Performant

Use Rust's strengths to handle large files and parallel workloads efficiently.

### Simple

Complexity should be introduced only when it solves a real problem.

### Extensible

The architecture should allow RICE to grow from a simple converter into a general-purpose conversion platform.

---

# License

License: MIT
