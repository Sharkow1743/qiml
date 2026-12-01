#![cfg(feature = "serde")]

use qiml::{de, se};
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct ServerConfig {
    server: ServerNode,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct ServerNode {
    #[serde(rename = "@host")]
    host: String,
    #[serde(rename = "@port")]
    port: String,
    #[serde(rename = "@tls")]
    tls: bool,
    route: RouteNode,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct RouteNode {
    #[serde(rename = "@path")]
    path: String,
    #[serde(rename = "$value")]
    target: String,
}

#[test]
fn test_typed_serde_roundtrip() {
    let input = r#"server host="0.0.0.0" port="8080" tls [
	route path="/api" | proxy-pass
]
"#;
    // Deserialize string directly to typed Rust struct
    let config: ServerConfig = de::from_str(input).expect("deserialize to struct");

    assert_eq!(config.server.host, "0.0.0.0");
    assert_eq!(config.server.port, "8080");
    assert!(config.server.tls);
    assert_eq!(config.server.route.path, "/api");
    assert_eq!(config.server.route.target, "proxy-pass");

    // Serialize typed struct back to QIML
    let serialized = se::to_string(&config).expect("serialize struct");
    let parsed_again: ServerConfig = de::from_str(&serialized).expect("roundtrip struct");
    assert_eq!(config, parsed_again);
}
