mod types;

use types::{ISCEDCatalog};
use pdfsink_rs::PdfDocument;

pub use pdfsink_rs::{Result};
use std::path::Path;

use std::vec::Vec;

impl ISCEDCatalog {

    pub fn from(path: &Path) -> Result<Self> {
        let pdf = PdfDocument::open(path)?;
        let keys = pdf.metadata.keys();
        println!("{}", format!("The Metadata is: {keys:?}"));
        Ok( ISCEDCatalog {
            version: 13,
            entries: Vec::new(),
            count: 0,
        })
    }

}