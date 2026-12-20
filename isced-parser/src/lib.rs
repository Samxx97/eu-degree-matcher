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
    let toc: TableOfContents = extract_toc(&pdf).unwrap();

    for (code, page_number) in toc {
        println!("TOC: {}, {:?}", code, page_number);
    };

    Ok(ISCEDCatalog {
        version: 13,
        entries: Vec::new(),
        count: 0,
    })

}