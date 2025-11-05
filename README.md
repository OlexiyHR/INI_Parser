# INI Parser

## Brief Description

The **INI Parser** is a Rust-based parser that reads and interprets configuration data written in the .ini format.
It can process both plain text input and files, extracting **sections**, **keys**, and **values**, and converting them into a structured form.
This makes it easy for other programs to access configuration settings, validate them, or use them during runtime.

## How the Parsing Works

The parsing process involves using the [`pest`](https://pest.rs/) library to define grammar rules that describe the structure of an INI file.  
The parser identifies sections, key-value pairs, and ignores comments and whitespace to produce clean, structured output.

### Parsing Steps

1. **Section Detection** – Each section is recognized by square brackets `[Section]`.  
2. **Key-Value Extraction** – Each line with the pattern `key = value` is parsed as a configuration entry.  
3. **Comments and Whitespace** – Lines starting with `;` or `#`, as well as empty lines, are ignored.  
4. **Data Structuring** – Parsed data is stored as a nested map structure:

   ```rust
   HashMap<String, HashMap<String, String>>
   ```
    where the outer map stores section names, and the inner map stores key-value pairs for each section.

## Example: Parsing a Simple INI File

For the input:

```ini
[main]
username=alice
password=secret
```

Running:
```bash
cargo run
```

Produces the parsed structure:
```rust
{
    "main": {
        "username": "alice",
        "password": "secret"
    }
}
```