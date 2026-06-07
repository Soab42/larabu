pub mod apache;
pub mod mysql;
pub mod postgresql;
pub mod redis;

pub use apache::ApacheService;
pub use mysql::MysqlService;
pub use postgresql::PostgresqlService;
pub use redis::RedisService;

use anyhow::Result;
use serde::{Deserialize, Serialize};

/// Canonical name identifying a managed service.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ServiceName {
    Apache,
    Nginx,
    Mysql,
    Redis,
    Postgresql,
}

impl std::fmt::Display for ServiceName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ServiceName::Apache => write!(f, "apache"),
            ServiceName::Nginx => write!(f, "nginx"),
            ServiceName::Mysql => write!(f, "mysql"),
            ServiceName::Redis => write!(f, "redis"),
            ServiceName::Postgresql => write!(f, "postgresql"),
        }
    }
}

/// Lifecycle state of a service.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ServiceStatus {
    Running,
    Stopped,
    Starting,
    Stopping,
    Failed,
    Unknown,
}

/// Trait every service controller must implement.
#[async_trait::async_trait]
pub trait ServiceController: Send + Sync {
    fn name(&self) -> ServiceName;
    async fn start(&self) -> Result<()>;
    async fn stop(&self) -> Result<()>;
    async fn status(&self) -> Result<ServiceStatus>;
    async fn reload(&self) -> Result<()>;
}
