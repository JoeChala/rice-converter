# Roadmap

Ideas that are **not built yet**, roughly in order. For what works today, see [README.md](README.md). This is a long-term project, part of a set of Rust tools I am making for myself, so nothing here has a date.

## Principles

- **Local first.** Conversions run on your machine, offline by default.
- **Small.** Weigh the size of the app before adding a dependency or a feature.
- **Safe.** A malformed file must not crash RICE or harm the system.
- **Simple.** Add complexity only when it solves a real problem.
- **Modular.** Adding a format should not mean changing unrelated ones.
- **Tested.** Every significant feature comes with tests.

## Images

- [ ] BMP, TIFF and GIF
- [ ] Lossy WebP output
- [ ] Resizing
- [ ] Compression
- [ ] Keep metadata: EXIF, IPTC and XMP (author, title, creation date, copyright, keywords)

## Command line

- [ ] `rice info <file>` and `rice formats`
- [ ] Progress and statistics
- [ ] Verbose logging and a quiet mode
- [ ] Dry run
- [ ] Pipes
- [ ] Watch a folder
- [ ] Shell completions
- [ ] Conversion history
- [ ] Configuration file: global defaults, settings per format, presets, environment variables and command-line overrides

## For file explorers

`rice-engine` is the API that a file explorer such as Rosily uses. The command line is built on the same library, so both offer the same conversions.

- [ ] List what a file can be converted to on this computer, and which helper program is missing
- [ ] Progress and cancellation for slow conversions

## Batches

- [ ] Parallel conversion and efficient scheduling
- [ ] Job queue, cancellation and retries

## File detection

- [ ] MIME types
- [ ] Corrupted file detection and format validation

## Documents

- [ ] TXT, Markdown, HTML, DOCX, PPTX and XLSX → PDF
- [ ] Markdown ↔ DOCX and HTML ↔ DOCX
- [ ] Possible helpers: Pandoc and LibreOffice

## PDF

- [ ] PDF → images, and images → PDF
- [ ] PDF → TXT and HTML
- [ ] PDF → DOCX, with a converter written from scratch and no LibreOffice. A PDF stores where each letter sits, so paragraphs, headings and tables have to be worked out
- [ ] Merge, split and extract pages
- [ ] Compression
- [ ] Metadata
- [ ] Passwords and encryption

## OCR

By running an installed Tesseract, so RICE itself stays small.

- [ ] Images and scanned PDFs → TXT
- [ ] Scanned PDF → searchable PDF

## Ebooks

- [ ] EPUB ↔ PDF
- [ ] EPUB → TXT
- [ ] Read and edit metadata
- [ ] Extract covers and chapters

## Performance

- [ ] Stream large files instead of holding whole images in memory
- [ ] Zero-copy processing and hardware acceleration, where they help

## Safety and releases

- [ ] Resource limits and sandboxing
- [ ] Controlled use of external programs
- [ ] Large-file and cross-platform tests
- [ ] Tested releases for Linux and Windows

## Not planned for now

These could come back if someone needs them.

- **MOBI, AZW and AZW3.** They are older Amazon formats, and many purchased books are copy-protected. EPUB is the open format.
- **A desktop app.** RICE is a command line and a library. Rosily, a separate file explorer, is planned as its visual side.
