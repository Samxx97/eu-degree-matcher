mod types;

pub use types::{ISCEDCatalog};
pub use pdfsink_rs::{Result};
pub use pdfsink_rs::PdfDocument;

use std::path::Path;
use std::vec::Vec;

 pub fn open_pdf(path: &Path) -> Result<ISCEDCatalog> {
    let pdf = PdfDocument::open(path)?;
    let keys = pdf.metadata.keys();
    println!("{}", format!("The Metadata is: {keys:?}"));
    Ok(ISCEDCatalog {
        version: 13,
        entries: Vec::new(),
        count: 0,
    })

}