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

