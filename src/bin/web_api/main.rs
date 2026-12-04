mod common;
mod private;
mod public;

use common::AppState;
use private::*;
use public::*;

use std::env;
use std::sync::Arc;

use axum::{
    Router,
    routing::{get, patch, post},
};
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
        .expect("PostgreSQL connection could not be established");

    let kp = AsymmetricKeyPair::generate()?;

    let app_state = AppState {
        pg_pool: pool,
        key_pair: Arc::new(kp),
    };

    let auth_routes = Router::new()
        .route("/register", post(register))
        .route("/login", post(log_in));

    let user_routes = Router::new()
        .route("/", post(create_user))
        .route("/me", patch(update_own_profile).delete(delete_own_account));

    let station_routes = Router::new()
        .route("/", get(list_stations).post(create_station))
        .route("/nearest", get(get_nearest_station))
        .route(
            "/{station_id}",
            patch(update_station).delete(delete_station),
        )
        .route("/{station_id}/report", get(weather_report))
        .route("/{station_id}/logs/export", get(export_station_logs))
        .route(
            "/{station_id}/devices",
            get(list_station_devices).post(create_device),
        );

    let device_routes =
        Router::new().route("/{device_id}", patch(update_device).delete(delete_device));

    let app = Router::new()
        .nest("/auth", auth_routes)
        .nest("/users", user_routes)
        .nest("/stations", station_routes)
        .nest("/devices", device_routes)
        .route("/logs", post(register_log))
        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    axum::serve(listener, app).await?;

    Ok(())
}
