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
    pub fn patterns() -> [&'static Regex; 6]  {[  
        regex!(r"^([0-9]{2})(.*)/\n$"), 
        regex!(r"^([0-9]{3})(.*)/\n$"),
        regex!(r"^([0-9]{4})(.*)/\n$"),
        regex!(r"^(Programmes)(.*):$"),
        regex!(r"^(Inclusions)$"),
        regex!(r"^(Exclusions)$")
    ]} 
}

impl FromStr for Attribute {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        let Some((idx, regx)) = Self::patterns().into_iter().enumerate().find(|(_, regx)| regx.is_match(s)) else {
            return Err(Error::AttributeParseError("No Attribute Could be extracted".to_string()));
        };

        let match_rng = regx.find(s).unwrap().range();
        let (start, end): (usize, usize) = (match_rng.start, match_rng.end);
        let (attr_str, data_str): (&str, &str) = (&s[start..end], &s[end..]); 
        match idx {
            0 => {
                 let (_ , [field_code, name]) = regx.captures(attr_str).unwrap().extract();
                 Ok(Self::BroaderCode(field_code.parse::<i32>().unwrap(), name))
            },
            1 => {
                 let (_ , [field_code, name]) = regx.captures(attr_str).unwrap().extract();
                 Ok(Self::NarrowCode(field_code.parse::<i32>().unwrap(), name))
            },
            2 => {
                 let (_ , [field_code, name]) = regx.captures(attr_str).unwrap().extract();
                 Ok(Self::DetailedCode(field_code.parse::<i32>().unwrap(), name))
            },
            3 => Ok(Self::Programmes(data_str)),
            4 => Ok(Self::Inclusions(data_str)),
            5 => Ok(Self::Exclusions(data_str)),
            _ => return Err(Error::AttributeParseError("No Attribute Could be extracted".to_string()))
        }
    }
}