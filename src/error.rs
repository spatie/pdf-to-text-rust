use std::{io, path::PathBuf, process::ExitStatus, time::Duration};

/// A failure to locate, read, run, or decode a PDF conversion.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// No executable was found in the common locations or PATH.
    #[error("The required pdftotext binary was not found or is not executable")]
    BinaryNotFound,
    /// The PDF could not be opened for reading.
    #[error("Could not read `{path}`")]
    PdfNotFound {
        /// The requested PDF.
        path: PathBuf,
        /// The underlying filesystem error.
        #[source]
        source: io::Error,
    },
    /// No PDF has been configured.
    #[error("No PDF has been configured; call set_pdf first")]
    PdfNotSet,
    /// Starting, waiting for, or reading the process failed.
    #[error("Could not run pdftotext: {0}")]
    Process(#[from] io::Error),
    /// The process exceeded its configured timeout and was killed and reaped.
    #[error("pdftotext exceeded its timeout of {0:?}")]
    Timeout(Duration),
    /// The converter exited unsuccessfully.
    #[error(
        "Could not extract text ({status}): {}",
        String::from_utf8_lossy(stderr)
    )]
    CouldNotExtractText {
        /// The process exit status.
        status: ExitStatus,
        /// Standard error, without a command line or password arguments.
        stderr: Vec<u8>,
    },
    /// The selected output encoding is not UTF-8; use `text_bytes` instead.
    #[error("pdftotext output is not UTF-8: {0}")]
    InvalidUtf8(#[from] std::string::FromUtf8Error),
}
