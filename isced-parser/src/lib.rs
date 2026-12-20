mod types;
mod extract;

use std::vec::Vec;
use std::path::Path;

pub use pdfsink_rs::{Result, Page};
pub use pdfsink_rs::PdfDocument;

pub use types::{ISCEDCatalog, TableOfContents};
use extract::extract_toc;

 pub fn from_pdf(path: &Path) -> Result<ISCEDCatalog> {
    let pdf = PdfDocument::open(path)?;
    let toc = extract_toc(&pdf);

    println!("{:?}", toc);
    Ok(ISCEDCatalog {
        version: 13,
        entries: Vec::new(),
        count: 0,
    })

}