use std::fmt;

use super::FileSourceError;

impl fmt::Display for FileSourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => f.write_str("file not found"),
            Self::NotAFile => f.write_str("not a file"),
            Self::NotALink => f.write_str("not a symbolic link"),
            Self::NotADirectory => f.write_str("not a directory"),
            Self::Io(text) => write!(f, "file read failed: {text}"),
        }
    }
}
