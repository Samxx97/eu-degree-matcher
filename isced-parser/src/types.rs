use serde::{Serialize, Deserialize};
use serde_json::Value;

use std::path::PathBuf;

#[derive(Debug, Clone, Serlialize, Deserialize, PartialEq)]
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

#[derive(Debug, Clone, Serlialize, Deserialize, PartialEq)]
pub struct ISCEDCatalog {
    pub version: i32,
    pub entries: Vec<ISCEDDetailedField>,
    pub count: usize
}

