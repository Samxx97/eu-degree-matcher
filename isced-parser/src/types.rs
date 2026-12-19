use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::range::Range;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ISCEDDetailedField {
    pub code: i32,
    pub broader_code: i32,
    pub narrow_code: i32,
    pub title: String,
    pub description: String,
    pub programmes: Vec<String>,  
    pub inclusions: String,
    pub exclusions: String
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ISCEDCatalog {
    pub version: i32,
    pub entries: Vec<ISCEDDetailedField>,
    pub count: usize
}

pub type TableOfContents<'a> = HashMap<&'a str, Range<u64>>;