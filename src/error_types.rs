use thiserror::Error;

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("io error")]
    Io(#[from] std::io::Error),

    #[error("binrw error")]
    Binrw(#[from] binrw::Error),

    #[error("invalid aseprite magic")]
    InvalidMagic,

    #[error("unsupported chunk type {0:#x}")]
    UnsupportedChunk(u16),
}
