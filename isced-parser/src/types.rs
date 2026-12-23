use serde::{Serialize, Deserialize};
use std::{collections::HashMap, range::Range};
use regex::{Regex, regex};
use std::str::FromStr;

use crate::error::{Error, Result};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ISCEDDetailedField {
    // standard codes
    pub code: i32,
    pub detailed_code: i32,
    pub narrow_code: i32,

    // title and description of detailed field
    pub title: String,
    pub description: String,
    // data 
    pub programmes: Vec<String>,  
    pub inclusions: String,
    pub exclusions: String
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ISCEDCatalog {
    pub version: i32,
    pub entries: Vec<ISCEDDetailedField>,
}

pub type TableOfContents = HashMap<String, Range<usize>>;

#[derive(Debug, Clone)]
pub enum Attribute {
    BroaderCode(i32, &'static str),
    NarrowCode(i32, &'static str),
    DetailedCode(i32, &'static str),
    Programmes(&'static str),
    Inclusions(&'static str),
    Exclusions(&'static str) 
}

impl Attribute {
    const PATTERNS: [&'static Regex; 4] = {
        regex!(r"^([9-0]{2})(.*)/\n$"),
        regex!(r"^([9-0]{3})(.*)/\n$"),
        regex!(r"^([9-0]{4})(.*)/\n$"),
        regex!(r"^(Programmes)(.*):$"),
        regex!(r"^(Inclusions)$"),
        regex!(r"^(Exclusions)$")
    };
}

impl FromStr for Attribute {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        let Some((idx, regx)) = Self::PATTERNS.iter().enumerate().find(|(_, &regx)| regx.is_match(s)) else {
            return Err(Error::AttributeParseError("No Attribute Could be extracted "));
        };
        match idx {
            0 => {
                 let (_ , [field_code, name]) = regx.captures(s).unwrap().extract();
                 Ok(Self::BroaderCode(field_code, name))
            },
            1 => {
                 let (_ , [field_code, name]) = regx.captures(s).unwrap().extract();
                 Ok(Self::NarrowCode(field_code, name))
            },
            2 => {
                 let (_ , [field_code, name]) = regx.captures(s).unwrap().extract();
                 Ok(Self::DetailedCode(field_code, name))
            },
            3 => {
                 let (_ , [_, description]) = regx.captures(s).unwrap().extract();
                 Ok(Self::Programmes(' '))
            },
            4 => Ok(Self::Inclusions(' ')),
            5 => Ok(Self::Exclusions(' ')),
        };
    }
}