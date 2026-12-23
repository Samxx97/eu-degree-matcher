mod types;
mod extract;

use std::vec::Vec;
use std::path::Path;
use std::collections::VecDeque;
use regex::Regex;

pub use pdfsink_rs::{PdfDocument, Page};

pub use types::{ISCEDCatalog, ISCEDDetailedField, TableOfContents};
use error::{Error, Result};

use extract::extract_toc;

 pub fn from_pdf(path: &Path) -> Result<ISCEDCatalog> {
    let pdf = PdfDocument::open(path)?;
    let toc: TableOfContents = extract_toc(&pdf).unwrap();

    let mut parsed_attributes = VecDeque::<Attribute>::with_capacity(10);
    let mut entries = Vec::<ISCEDDetailedField>::new();
     
    for (code, pages_range) in toc {
        let mut chunks;
        // Combine the pages for each Broader Field
        // of which there are a total of 11
        let text: [&str]  = pdf
            .pages
            .as_slice()[pages_range]
            .iter()
            .map(|page| page.extract_text().lines())
            .flatten()
            .collect();

        while let Some(new_chunk) = text.iter().rev() {
            let Some(extracted_attribute) = Attribute::FromStr(new_chunk) else {
                chunks += new_chunk;
                continue
            };
        };
    };
    println!("\n\n\ncode: {} pages: {}\n\n\n" ,code ,entry_pages);

    Ok(ISCEDCatalog {
        version: 13,
        entries: Vec::new(),
    })
}