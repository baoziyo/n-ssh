use nssh_core::config::models::*;
use nssh_core::config::{load_config_with_path, save_config_with_path};
use std::fs;

#[test]
fn test_default_config() {
    let config = Config::default();
    assert_eq!(config.version, 1);
    assert_eq!(config.groups.len(), 1);
    assert_eq!(config.groups[0].name, "默认分组");
}

#[test]
fn test_connection_defaults() {
    let json = r#"{"id":"1","name":"test","host":"1.1.1.1"}"#;
    let conn: Connection = serde_json::from_str(json).unwrap();
    assert_eq!(conn.port, 22);
    assert_eq!(conn.user, "root");
    assert_eq!(conn.keep_alive, 30);
    assert_eq!(conn.auth_type, AuthType::Password);
}

#[test]
fn test_config_roundtrip() {
    let config = Config::default();
    let json = serde_json::to_string(&config).unwrap();
    let parsed: Config = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed.version, config.version);
    assert_eq!(parsed.groups.len(), config.groups.len());
}

#[test]
fn test_save_and_load_with_path() {
    let tmp = std::env::temp_dir().join("nssh_test_config_rt");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let path = tmp.join("test.json");

    let config = Config::default();
    save_config_with_path(&config, &path).unwrap();
    let loaded = load_config_with_path(&path).unwrap();
    assert_eq!(loaded.version, 1);
    assert_eq!(loaded.groups.len(), 1);

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_auth_type_serde() {
    let conn = Connection {
        id: "1".into(),
        name: "t".into(),
        host: "h".into(),
        port: 22,
        user: "u".into(),
        auth_type: AuthType::PublicKey,
        save_password: false,
        identity_file: None,
        keep_alive: 30,
        favorite_paths: vec![],
    };
    let json = serde_json::to_string(&conn).unwrap();
    assert!(json.contains("publicKey"));
    let parsed: Connection = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed.auth_type, AuthType::PublicKey);
}
