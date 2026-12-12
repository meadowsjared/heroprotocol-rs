use thiserror::Error;

/// Errors returned by `heroprotocol` when reading MPQ archives or decoding replay streams.
#[derive(Debug, Error)]
pub enum Error {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("invalid MPQ header: {0}")]
    InvalidMpqHeader(String),

    #[error("invalid MPQ table type: {0}")]
    InvalidTableType(String),

    #[error("file not found in MPQ archive: {0}")]
    FileNotFound(String),

    #[error("encrypted MPQ files are not supported")]
    EncryptedFile,

    #[error("unsupported MPQ compression type: {0}")]
    UnsupportedCompression(u8),

    #[error("decompression error: {0}")]
    Decompression(String),

    #[error("truncated data while decoding: {0}")]
    Truncated(String),

    #[error("corrupted data while decoding: {0}")]
    Corrupted(String),

    #[error("unsupported protocol build: {0}")]
    UnsupportedProtocol(u32),

    #[error("invalid query: {0}")]
    InvalidQuery(String),
}

pub type Result<T> = std::result::Result<T, Error>;
