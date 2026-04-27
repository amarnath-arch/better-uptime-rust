use std::env;

use dotenvy::dotenv;

pub struct Config {
    pub database_url: String,
}

impl Default for Config {
    fn default() -> Self {
        dotenv().ok();
        let db_url: String = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

        Self {
            database_url: db_url,
        }
    }
}
