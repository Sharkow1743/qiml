# qiml (qiml isn't minimizable language)

QIML is a general-purpose format that is meant to be human-readable

[![Crates.io](https://img.shields.io/crates/v/qiml.svg)](https://crates.io/crates/qiml)
[![Documentation](https://docs.rs/qiml/badge.svg)](https://docs.rs/qiml)
[![License](https://img.shields.io/badge/license-MIT%20-blue.svg)](LICENSE)

---

## Format
### Header
An optional header at the top of the document
```qiml
!your_format
```

### Nodes and parameters
A node begins with its name followed by parameters separated by whitespace. Nodes can be either container or value

There are two types of parameters: key-value and flag. First ones are written as `key="val"`. Flags are written as just name. Parameters cannot have same name
```qiml
node param1="val" param2
```

### Node content
There are 5 types of node bodies:
 - Empty value: `node`
 - Empty container: `node []`
 - Container: `node [ \n ... \n ]`
 - Inline value: `node | content`
 - Next-line value: `node : \n content`

### Footer
A value node can have optional footer
```qiml
node | content
    @ footer content
```

### Full example
Example that uses all features:
```qiml
!header

value_node flag key="value"
empty_container []

container [
    inline_val | hello world
        @ optional footer
    
    next_line_val :
        value on next line
]
```

---

## Installation

Add `qiml` to `Cargo.toml`:
```toml
[dependencies]
qiml = "0.1"
```

You can disable `Serde` support:
```toml
[dependencies]
qiml = { version = "0.1", default-features = false }
```

---

## Usage examples

### Serde

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Config {
    server: Server,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Server {
    host: String,
    port: u16,
    tls: bool, //flag
    routes: Vec<Route>, // nested container
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Route {
    path: String,
    target: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let qiml_text = r#"
        server host="0.0.0.0" port="8080" tls [
            route path="/api" | https://api.internal
            route path="/web" | https://web.internal
        ]
    "#;

    // deserialization
    let config: Config = qiml::from_str(qiml_text)?;
    println!("Host: {}:{}", config.server.host, config.server.port);

    // serialization
    let serialized = qiml::to_string(&config)?;
    println!("\nSerialized QIML:\n{}", serialized);

    Ok(())
}
```

---

### Untyped
If you don't know the scema
```rust
use qiml::Document;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = r#"
        !manifest
        server host="0.0.0.0" port="8080" tls [
            endpoint | /status
        ]
    "#;

    // parsing
    let doc = Document::parse(input)?;

    // print header
    if let Some(header) = &doc.header {
        println!("Format type: !{header}");
    }

    // print nodes and parameters
    for node in &doc.nodes {
        println!("Node: {}", node.name);
        for param in &node.params {
            match &param.value {
                Some(val) => println!("  {} = \"{}\"", param.key, val),
                None => println!("  flag: {}", param.key),
            }
        }
    }

    Ok(())
}
```
