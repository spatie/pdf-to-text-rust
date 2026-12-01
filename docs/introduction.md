---
title: Introduction
weight: 1
---

Extract text from PDFs using the installed Poppler or Xpdf `pdftotext` program.

```rust
# fn main() -> Result<(), Box<dyn std::error::Error>> {
use spatie_pdf_to_text::Pdf;
# std::env::set_current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures"))?;

let text = Pdf::get_text("book.pdf")?;
# assert_eq!(text, "This is a dummy PDF");
# Ok(())
# }
```

- [Install the package and converter](installation-and-setup.md).
- [Configure options, passwords and timeouts](usage.md).
- [Run tests and quality checks](testing.md).
