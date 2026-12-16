mod types;

use std::path::Path;
pub use types::ISCEDCatalog

use pdfsink_rs::PdfDocument

impl ISCEDCatalog {

    pub fn from(path: Path) -> Result<Self> {
        let pdf = PdfDocument::open(path)?;
        let keys = pdf.metadata.key();
        println!(format!("The Metadata is: {keys:?}"))
    }

}