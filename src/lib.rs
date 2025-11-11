#![doc = include_str!("../README.md")]

use pest::Parser;
use pest_derive::Parser;
use std::collections::HashMap;
use thiserror::Error;

/// A parser for INI documents using Pest grammar.
#[derive(Parser)]
#[grammar = "ini_grammar.pest"]
pub struct INIParser;

/// Errors for INI parsing
#[derive(Error, Debug)]
pub enum ParseError {
    #[error("Pest parsing failed: {0}")]
    PestError(#[from] Box<pest::error::Error<Rule>>), // Boxed large variant

    #[error("Key-value pair found outside of section: {0}")]
    PairOutsideSection(String),
}

/// Parsed INI structure: section -> (key -> value)
pub type IniMap = HashMap<String, HashMap<String, String>>;

/// Extract key and value from a `pair` rule
fn extract_key_value(pair: pest::iterators::Pair<Rule>) -> Option<(String, String)> {
    let mut inner = pair.into_inner();
    let key = inner.next()?.as_str().trim().to_string();
    let value = inner.next()?.as_str().trim().to_string();
    Some((key, value))
}

/// Parses INI text and returns a nested HashMap: section -> key -> value
pub fn parse_ini(input: &str) -> Result<IniMap, ParseError> {
    let mut result: IniMap = HashMap::new();
    let mut current_section: Option<String> = None;

    // Parse the whole file
    let file_pair =
        INIParser::parse(Rule::file, input).map_err(|e| ParseError::PestError(Box::new(e)))?;
    let file_pair = file_pair.into_iter().next().unwrap();

    for pair in file_pair.into_inner() {
        match pair.as_rule() {
            Rule::section => {
                // section inner: name then zero or more (pair|comment|NEWLINE)
                let mut inner = pair.into_inner();
                // first inner is the section name
                if let Some(name_pair) = inner.next() {
                    let section_name = name_pair.as_str().to_string();
                    current_section = Some(section_name.clone());
                    result.entry(section_name.clone()).or_default();
                }
                // process remaining inner tokens for this section
                for inner_pair in inner {
                    if inner_pair.as_rule() == Rule::pair
                        && let Some((k, v)) = extract_key_value(inner_pair)
                        && let Some(sec) = current_section.as_ref()
                    {
                        result.get_mut(sec).unwrap().insert(k, v);
                    }
                }
            }

            Rule::pair => {
                // Top-level pair outside any section -> error
                return Err(ParseError::PairOutsideSection(pair.as_str().to_string()));
            }

            Rule::comment | Rule::NEWLINE => {
                // ignore
            }

            _ => {
                // ignore anything else
            }
        }
    }

    Ok(result)
}
