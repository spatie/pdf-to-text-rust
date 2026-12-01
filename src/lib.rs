#![doc = include_str!("../README.md")]

mod binary;
mod error;
mod pdf;

pub use error::Error;
pub use pdf::Pdf;

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
