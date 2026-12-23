use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
pub enum Error {
    #[error("PDF Extraction error {0}")]
    PDFParseError(#[from] pdfsink_rs::Error),

    #[error("Attribute Parse error {0}")]
    AttributeParseError(String),
}
