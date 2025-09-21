use std::{env, error::Error};

use clap::Parser;
use dotenvy::dotenv;

#[derive(Debug, Parser)]
pub struct Args {
    #[clap(short, long, default_value_t = 8001)]
    pub port: u16,
}

#[allow(non_camel_case_types)]
enum EnvVars {
    DATABASE_URL,
}

impl EnvVars {
    fn as_str(&self) -> &'static str {
        match self {
            EnvVars::DATABASE_URL => "DATABASE_URL",
        }
    }
}

pub struct AppConfig {
    pub db_url: String,
}

impl AppConfig {
    pub fn load() -> Result<Self, Box<dyn Error>> {
        dotenv();
        let db_url = env::var(EnvVars::DATABASE_URL.as_str())?;

        Ok(Self { db_url })
    }
}
