use figment::{Figment, providers::Env};
use std::net::IpAddr;

// Figment lê variáveis de ambiente e preenche esta struct automaticamente.
// Ex: IP=0.0.0.0 PORT=8080 cargo run
#[derive(Debug, serde::Deserialize)]
pub struct Config {
    #[serde(default = "default_ip")]
    pub ip: IpAddr,
    #[serde(default = "default_port")]
    pub port: u16,
}

fn default_ip() -> IpAddr {
    "127.0.0.1".parse().unwrap()
}

fn default_port() -> u16 {
    3000
}

impl Config {
    pub fn try_build() -> anyhow::Result<Self> {
        let config = Figment::new()
            .merge(Env::raw())
            .extract()?;
        Ok(config)
    }
}
