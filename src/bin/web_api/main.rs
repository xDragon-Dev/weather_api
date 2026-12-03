mod common;
mod private;
mod public;

use common::AppState;
use private::*;
use public::*;

use std::env;
use std::sync::Arc;

use axum::{Router, routing::post};
use pasetors::keys::{AsymmetricKeyPair, Generate};
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let database_url =
        env::var("DATABASE_URL").expect(r#"Environment variable "DATABASE_URL" must be set"#);

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Pstgresql connection could not be stablished");

    let kp = AsymmetricKeyPair::generate()?;

    let app_state = AppState {
        pg_pool: pool,
        key_pair: Arc::new(kp),
    };

    let app = Router::new()
        .route("/register", post(register))
        .route("/create_user", post(create_user))
        .route("/log_in", post(log_in))
        .route("/weather_report", post(weather_report))
        .route("/export_station_logs", post(export_station_logs))
        .route("/register_log", post(register_log))
        .route("/create_station", post(create_station))
        .route("/create_device", post(create_device))
        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    axum::serve(listener, app).await?;

    Ok(())
}
