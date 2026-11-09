use anyhow::{Result, Error};
use diesel::SqliteConnection;
use diesel_async::pooled_connection::deadpool::{Object, Pool as BasePool};
use diesel_async::pooled_connection::AsyncDieselConnectionManager;
use diesel_async::sync_connection_wrapper::SyncConnectionWrapper;

type Connection = SyncConnectionWrapper<SqliteConnection>;

pub struct Pool {
    pub pool: BasePool<Connection>,
}

impl Pool {
    pub fn new(uri: &String) -> Result<Self> {
        let manager = AsyncDieselConnectionManager::<Connection>::new(uri);
        let pool: BasePool<Connection>  = BasePool::builder(manager).build()?;
        Ok(Self { pool })
    }
    
    pub async fn get(&self) -> Result<Object<Connection>> {
        self.pool.get().await.map_err(Error::msg)
    }
}
