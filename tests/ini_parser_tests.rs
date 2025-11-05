use anyhow::{Result};
use ini_parser::{parse_ini};

#[test]
fn simple_ini_parse() -> Result<()> {
    parse_ini("[main]\nkey=value")?;
    Ok(())
}