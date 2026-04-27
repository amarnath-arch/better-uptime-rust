use diesel::prelude::*;

use crate::config::Config;

pub struct Store {
    pub connection: PgConnection,
}

impl Store {
    pub fn new() -> Result<Self, ConnectionError> {
        let config = Config::default();
        let db_url = config.database_url;

        let cn = PgConnection::establish(&db_url)?;

        Ok(Self { connection: cn })
    }
}
