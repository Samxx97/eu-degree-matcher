mod types;

pub use types::{ISCEDCatalog, TableOfContents};
pub use pdfsink_rs::{Result, Page};
pub use pdfsink_rs::PdfDocument;

use std::path::Path;
use std::vec::Vec;
use std::collections::HashMap;
use std::iter::Iterator;
use std::range::Range;
use regex::Regex;

const ENTRY_PATTERN: &str = r"^([0-9]{2})(\D*)([0-9]+)$";

fn extract_index<'a>(doc: &'a PdfDocument) -> Option<TableOfContents<'a>> {
    let mut pages_iter = doc.pages.iter();
    let Some(page) = pages_iter.find(| &page | page.extract_text().contains("Contents")) else {
       return None
    };
    let index_page_text = page.extract_text();

    let regx = Regex::new(ENTRY_PATTERN).unwrap();
    let entries: Vec<(&str, u64)> = index_page_text
        .lines()
        .filter(|line| regx.is_match(line))
        .map(|line| regx.captures(line).unwrap().extract())
        .map(|(_, [code, _, page_number])| (code, page_number.parse::<u64>().unwrap()))
        .collect();

    let mut toc_entries: Vec<(&str, Range<u64>)> = entries
        .windows(2)
        .map(|w| {
            let (_c1, p1) = w[0];
            let (c2, p2) = w[1];
            (c2, Range::from(p1..p2))
        })
        .collect();
    let iter = std::iter::from_fn(|| {
        toc_entries.pop()
    });
    return Some(TableOfContents::from_iter(iter));
}

 pub fn from_pdf(path: &Path) -> Result<ISCEDCatalog> {
    let pdf = PdfDocument::open(path)?;
    let entries = extract_index(&pdf);
    println!("{:?}", entries);
    Ok(ISCEDCatalog {
        version: 13,
        entries: Vec::new(),
        count: 0,
    })

}