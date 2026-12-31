use std::path::PathBuf;
use std::{fmt, io};

use image::ImageError;

use crate::FileType;

/// Why a conversion failed.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    Read { path: PathBuf, source: io::Error },
    UnknownType { path: PathBuf },
    Unsupported { from: FileType, to: FileType },
    Animated { path: PathBuf },
    OutputExists { path: PathBuf },
    OutputIsInput { path: PathBuf },
    Decode { path: PathBuf, source: ImageError },
    Encode { path: PathBuf, source: ImageError },
    Write { path: PathBuf, source: io::Error },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { path, source } => write!(f, "cannot read {}: {source}", path.display()),
            Self::UnknownType { path } => write!(f, "unknown file type: {}", path.display()),
            Self::Unsupported { from, to } => write!(f, "cannot convert {from} to {to}"),
            Self::Animated { path } => write!(
                f,
                "{} is animated; only still images can be converted",
                path.display()
            ),
            Self::OutputExists { path } => write!(f, "{} already exists", path.display()),
            Self::OutputIsInput { path } => write!(
                f,
                "the result would replace {} itself; rename the input first",
                path.display()
            ),
            Self::Decode { path, source } => {
                write!(f, "cannot decode {}: {source}", path.display())
            }
            Self::Encode { path, source } => {
                write!(f, "cannot encode {}: {source}", path.display())
            }
            Self::Write { path, source } => write!(f, "cannot write {}: {source}", path.display()),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Read { source, .. } | Self::Write { source, .. } => Some(source),
            Self::Decode { source, .. } | Self::Encode { source, .. } => Some(source),
            Self::UnknownType { .. }
            | Self::Unsupported { .. }
            | Self::Animated { .. }
            | Self::OutputExists { .. }
            | Self::OutputIsInput { .. } => None,
        }
    }
}
