use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::Error;

pub(crate) fn find() -> Result<PathBuf, Error> {
    let common = [
        "/usr/bin/pdftotext",
        "/usr/local/bin/pdftotext",
        "/opt/homebrew/bin/pdftotext",
        "/opt/local/bin/pdftotext",
        r"C:\Program Files\xpdf-tools-win\bin64\pdftotext.exe",
    ];
    if let Some(path) = common
        .iter()
        .map(PathBuf::from)
        .find(|path| executable(path))
    {
        return Ok(path);
    }

    let path = std::env::var_os("PATH").ok_or(Error::BinaryNotFound)?;
    std::env::split_paths(&path)
        .map(|directory| {
            directory.join(if cfg!(windows) {
                "pdftotext.exe"
            } else {
                "pdftotext"
            })
        })
        .find(|path| executable(path))
        .ok_or(Error::BinaryNotFound)
}

fn executable(path: &Path) -> bool {
    let Ok(metadata) = fs::metadata(path) else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.is_file() && metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        metadata.is_file()
    }
}
