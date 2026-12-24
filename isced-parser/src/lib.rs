mod types;
mod extract;
mod error;

use std::vec::Vec;
use std::path::Path;
use std::collections::VecDeque;
use std::str::FromStr;

pub use pdfsink_rs::{PdfDocument, Page};

use types::{ISCEDCatalog, ISCEDDetailedField, TableOfContents};
use crate::error::{Result};
use crate::types::Attribute;

use extract::extract_toc;

 pub fn from_pdf(path: &Path) -> Result<ISCEDCatalog> {
    let pdf = PdfDocument::open(path)?;
    let toc: TableOfContents = extract_toc(&pdf).unwrap();

    let mut parsed_attributes = VecDeque::<Attribute>::with_capacity(10);
    let mut entries = Vec::<ISCEDDetailedField>::new();
     
    for (code, pages_range) in toc {
        let mut chunks = String::new();
        // Combine the pages for each Broader Field
        // of which there are a total of 11
        let text: Vec<&str>  = pdf
            .pages
            .as_slice()[pages_range]
            .iter()
            .map(|page| page.extract_text().lines().collect::<Vec<>>())
            .flatten()
            .collect();

        while let Some(new_chunk) = text.iter().rev().next() {
            let Some(extracted_attribute) = Attribute::from_str(new_chunk).ok() else {
                chunks += new_chunk.to_owned();
                continue
            };
        };
    };

    Ok(ISCEDCatalog {
        version: 13,
        entries: Vec::new(),
    })
}