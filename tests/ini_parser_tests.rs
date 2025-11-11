use anyhow::{Context, Result};
use ini_parser_hromiak::{INIParser, Rule};
use pest::Parser;

#[test]
fn parses_basic_section() -> Result<()> {
    let input = "[main]\nkey=value";
    let pairs = INIParser::parse(Rule::file, input).context("failed to parse basic section")?;
    assert_eq!(pairs.as_str(), input);
    Ok(())
}

#[test]
fn parses_comment() -> Result<()> {
    let input = "; this is a comment\n";
    let pairs = INIParser::parse(Rule::comment, input).context("failed to parse ; comment")?;
    assert_eq!(pairs.as_str(), "");
    Ok(())
}

#[test]
fn parses_comment_with_hash() -> Result<()> {
    let input = "# hash comment\n";
    let pairs = INIParser::parse(Rule::comment, input).context("failed to parse # comment")?;
    assert_eq!(pairs.as_str(), "");
    Ok(())
}

#[test]
fn parses_key_value_pair() -> Result<()> {
    let input = "user = admin\n";
    let pairs = INIParser::parse(Rule::pair, input).context("failed to parse key-value pair")?;
    assert_eq!(pairs.as_str(), input);
    Ok(())
}

#[test]
fn parses_key_value_without_spaces() -> Result<()> {
    let input = "user=admin\n";
    let pairs =
        INIParser::parse(Rule::pair, input).context("failed to parse key=value without spaces")?;
    assert_eq!(pairs.as_str(), input);
    Ok(())
}

#[test]
fn parses_value_with_spaces() -> Result<()> {
    let input = "title = My App Config\n";
    let pairs = INIParser::parse(Rule::pair, input).context("failed to parse value with spaces")?;
    assert_eq!(pairs.as_str(), input);
    Ok(())
}

#[test]
fn parses_empty_value() -> Result<()> {
    let input = "key = \n";
    let pairs = INIParser::parse(Rule::pair, input).context("failed to parse empty value")?;
    assert_eq!(pairs.as_str(), input);
    Ok(())
}

#[test]
fn parses_whole_file_with_multiple_sections() -> Result<()> {
    let input = r#"[main]
key=value

[db]
host=localhost
"#;
    let pairs =
        INIParser::parse(Rule::file, input).context("failed to parse multi-section file")?;
    assert_eq!(pairs.as_str(), input);
    Ok(())
}

#[test]
fn parses_section_with_comments_and_blank_lines() -> Result<()> {
    let input = r#"[main]
; first comment

key=value
# second comment
"#;
    let pairs = INIParser::parse(Rule::section, input)
        .context("failed to parse section with comments and blank lines")?;
    assert_eq!(pairs.as_str(), input);
    Ok(())
}

#[test]
fn parses_section_name_with_dash_and_underscore() -> Result<()> {
    let input = "[db-config_1]\nkey=value\n";
    let pairs = INIParser::parse(Rule::section, input)
        .context("failed to parse section name with dash/underscore")?;
    assert_eq!(pairs.as_str(), input);
    Ok(())
}

#[test]
fn parses_key_with_dash_and_underscore() -> Result<()> {
    let input = "api_key-test = 12345\n";
    let pairs =
        INIParser::parse(Rule::pair, input).context("failed to parse key with dash/underscore")?;
    assert_eq!(pairs.as_str(), input);
    Ok(())
}

#[test]
fn parses_value_with_symbols() -> Result<()> {
    let input = "path = /usr/local/bin:$PATH\n";
    let pairs =
        INIParser::parse(Rule::pair, input).context("failed to parse value with symbols")?;
    assert_eq!(pairs.as_str(), input);
    Ok(())
}

#[test]
fn allows_blank_lines_between_sections() -> Result<()> {
    let input = "[first]\nkey=1\n\n\n[second]\nkey=2\n";
    let pairs = INIParser::parse(Rule::file, input)
        .context("failed to parse file with blank lines between sections")?;
    assert_eq!(pairs.as_str(), input);
    Ok(())
}

#[test]
fn fails_on_missing_brackets_in_section() {
    let input = "main]\nkey=value\n";
    let result = INIParser::parse(Rule::file, input);
    assert!(result.is_err(), "Should fail without opening bracket");
}
