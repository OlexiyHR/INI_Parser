use std::collections::HashMap;
use pest::Parser;
use pest_derive::Parser;
use thiserror::Error;

/// A parser for INI documents using Pest grammar.
#[derive(Parser)]
#[grammar = "ini_grammar.pest"]
pub struct INIParser;

/// Errors for INI parsing
#[derive(Error, Debug)]
pub enum ParseError {
    #[error("Pest parsing failed: {0}")]
    PestError(#[from] pest::error::Error<Rule>),

    #[error("Key-value pair found outside of section: {0}")]
    PairOutsideSection(String),
}

/// Parses INI text and returns a nested HashMap: section -> key -> value
pub fn parse_ini(input: &str) -> Result<HashMap<String, HashMap<String, String>>, ParseError> {
    let mut result: HashMap<String, HashMap<String, String>> = HashMap::new();
    let pairs = INIParser::parse(Rule::file, input)?;
    let mut current_section = None;

    for entry in pairs {
        match entry.as_rule() {
            Rule::section => {
                let sec_name = entry.as_str().trim_matches(&['[', ']'][..]).to_string();
                current_section = Some(sec_name.clone());
                result.entry(sec_name).or_insert_with(HashMap::new);
            }
            Rule::pair => {
                if let Some(sec) = &current_section {
                    let mut inner_rules = entry.into_inner();
                    let key = inner_rules.next().unwrap().as_str().to_string();
                    let value = inner_rules.next().unwrap().as_str().to_string();
                    result.get_mut(sec).unwrap().insert(key, value);
                } else {
                    return Err(ParseError::PairOutsideSection(entry.as_str().to_string()));
                }
            }
            Rule::comment | Rule::NEWLINE => {
            }
            _ => {}
        }
    }

    Ok(result)
}