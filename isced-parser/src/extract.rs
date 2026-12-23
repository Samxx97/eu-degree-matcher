use std::{vec::Vec, iter::Iterator, range::Range};
use regex::Regex;
use pdfsink_rs::PdfDocument;

use crate::types::{TableOfContents};

const TOC_ENTRY_PATTERN: &str = r"^([0-9]{2})(\D*)([0-9]+)$";

pub fn extract_toc(doc: &PdfDocument) -> Option<TableOfContents> {
    // Extract The Index page from the pages
    let Some(index) = doc.pages.iter()
        .map(| page | page.extract_text())
        .find(| page | page.contains("Contents")) else {
        return None
    };
    let regx = Regex::new(TOC_ENTRY_PATTERN).unwrap();

    // Construct the Table Of Contents
    let entries = index
        .lines()
        .filter(|line| regx.is_match(line)) // return lines from Index which match the given pattern
        .map(|line| regx.captures(line).unwrap().extract()) // transform into Captured Groups 
        // 1 Full Match + 3 Groups Inside the TOC_ENTRY_PATTERN, we care only about the first and last
        .map(|(_, [code, _, page_number])| (code, page_number.parse::<usize>().unwrap()))
        .collect::<Vec<(&str, usize)>>();

    // Map Entries into Ranges
    let mut toc_entries = entries
        .windows(2)
        .map(|w| {
            let (c1, p1) = w[0];
            let (_c2, p2) = w[1];
            (String::from(c1), Range::from((p1-1)..p2))
        })
        .collect::<Vec<(String, Range<usize>)>>();

    return Some(TableOfContents::from_iter(
        std::iter::from_fn(|| { toc_entries.pop() })
    ));
}