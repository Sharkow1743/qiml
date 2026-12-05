#![cfg(feature = "serde")]

use qiml::{de, se};
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
enum Mode {
    #[serde(rename = "primary")]
    Primary,
    #[serde(rename = "secondary")]
    Secondary,
}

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
    #[serde(rename = "@mode")]
    mode: Mode,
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
    let input = r#"server host="0.0.0.0" port="8080" tls=true mode=primary [
	route path="/api" | proxy-pass
]
"#;
    let config: ServerConfig = de::from_str(input).expect("deserialize to struct");

    assert_eq!(config.server.host, "0.0.0.0");
    assert_eq!(config.server.port, "8080");
    assert!(config.server.tls);
    assert_eq!(config.server.mode, Mode::Primary);
    assert_eq!(config.server.route.path, "/api");
    assert_eq!(config.server.route.target, "proxy-pass");

    let serialized = se::to_string(&config).expect("serialize struct");
    assert!(serialized.contains("tls=true"));
    assert!(serialized.contains("mode=primary"));
    let parsed_again: ServerConfig = de::from_str(&serialized).expect("roundtrip struct");
    assert_eq!(config, parsed_again);
}
