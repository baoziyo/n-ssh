use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub version: u32,
    #[serde(default)]
    pub groups: Vec<Group>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: 1,
            groups: vec![Group {
                id: uuid::Uuid::new_v4().to_string(),
                name: "默认分组".to_string(),
                expanded: true,
                children: vec![],
            }],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Group {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub expanded: bool,
    #[serde(default)]
    pub children: Vec<Connection>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Connection {
    pub id: String,
    pub name: String,
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default = "default_user")]
    pub user: String,
    #[serde(default)]
    pub auth_type: AuthType,
    #[serde(default)]
    pub save_password: bool,
    pub identity_file: Option<String>,
    #[serde(default = "default_keepalive")]
    pub keep_alive: u32,
    #[serde(default)]
    pub favorite_paths: Vec<String>,
}

fn default_port() -> u16 { 22 }
fn default_user() -> String { "root".to_string() }
fn default_keepalive() -> u32 { 30 }

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum AuthType {
    Password,
    PublicKey,
}

impl Default for AuthType {
    fn default() -> Self { Self::Password }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
