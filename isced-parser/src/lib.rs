mod types;

pub use types::{ISCEDCatalog, TableOfContents};
pub use pdfsink_rs::{Result, Page};
pub use pdfsink_rs::PdfDocument;

use std::path::Path;
use std::vec::Vec;
use std::iter::Iterator;
use std::range::Range;
use regex::Regex;

const ENTRY_PATTERN: &str = r"^([0-9]{2})(\D*)([0-9]+)$";

fn extract_index(doc: &PdfDocument) -> Option<TableOfContents> {
    // Extract The Index page from the pages
    let Some(index) = doc.pages.iter()
        .map(| page | page.extract_text())
        .find(| page | page.contains("Contents")) else {
        return None
    };
    let regx = Regex::new(ENTRY_PATTERN).unwrap();

    // Construct the Table Of Contents
    let entries = index
        .lines()
        .filter(|line| regx.is_match(line)) // return lines from Index which match the given pattern
        .map(|line| regx.captures(line).unwrap().extract()) // transform into Captured Groups 
        .map(|(_, [code, _, page_number])| (code, page_number.parse::<u64>().unwrap()))
        .collect::<Vec<(&str, u64)>>();

    let mut toc_entries = entries
        .windows(2)
        .map(|w| {
            let (_c1, p1) = w[0];
            let (c2, p2) = w[1];
            (String::from(c2), Range::from(p1..p2))
        })
        .collect::<Vec<(String, Range<u64>)>>();

    return Some(TableOfContents::from_iter(
        std::iter::from_fn(| | { toc_entries.pop() })
    ));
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