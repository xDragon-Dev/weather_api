use pasetors::keys::AsymmetricKeyPair;
use pasetors::version4::V4;
use sqlx::{Pool, Postgres};
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub pg_pool: Pool<Postgres>,
    pub key_pair: Arc<AsymmetricKeyPair<V4>>,
}
