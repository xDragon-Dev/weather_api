use crate::common::AppState;

use time::OffsetDateTime;

use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
};

use sha2::{Digest, Sha256};
use uuid::Uuid;
use validator::Validate;
use weather_api::prelude::*;
use rand::Rng;

pub async fn register_log(
    State(app_state): State<AppState>,
    headers: HeaderMap,
    Json(register_log_request): Json<RegisterLogRequest>,
) -> Result<StatusCode, AppError> {
    let api_key = headers
        .get("x-api-key")
        .and_then(|v| v.to_str().ok())
        .ok_or(AppError::Authentication)?;

    let mut hasher = Sha256::new();
    hasher.update(api_key.as_bytes());
    let api_key_hash = hex::encode(hasher.finalize());

    let device_id: Uuid = sqlx::query_scalar("SELECT id FROM devices WHERE api_key_hash = $1")
        .bind(&api_key_hash)
        .fetch_optional(&app_state.pg_pool)
        .await?
        .ok_or(AppError::Authentication)?;

    let now = OffsetDateTime::now_utc();

    sqlx::query("INSERT INTO logs(device_id, timestamp, temp, hum, air_q) VALUES ($1,$2,$3,$4,$5)")
        .bind(device_id)
        .bind(now)
        .bind(register_log_request.temp)
        .bind(register_log_request.hum)
        .bind(register_log_request.air_q)
        .execute(&app_state.pg_pool)
        .await?;

    Ok(StatusCode::CREATED)
}

pub async fn create_user(
    State(app_state): State<AppState>,
    caller: PASETOPayLoad, // <-- Axum valida el token PASETO automáticamente
    Json(req): Json<CreateUserRequest>,
) -> Result<StatusCode, AppError> {
    let allowed = match (&caller.role, &req.role) {
        (PASETORole::Admin, _) => true, // Admin crea cualquiera
        (PASETORole::Operator, PASETORole::Operator | PASETORole::Viewer) => true,
        _ => false,
    };

    if !allowed {
        return Err(AppError::Authorization);
    }

    req.validate()?;

    let password_hash = hash(req.password).await?;
    let sql_role: SQLRole = req.role.into();

    sqlx::query("INSERT INTO users(id, name, email, pass_hash, role) VALUES ($1, $2, $3, $4, $5)")
        .bind(Uuid::now_v7())
        .bind(req.name)
        .bind(req.email)
        .bind(password_hash)
        .bind(sql_role)
        .execute(&app_state.pg_pool)
        .await?;

    Ok(StatusCode::CREATED)
}

pub async fn create_station(
    State(app_state): State<AppState>,
    payload: PASETOPayLoad,
    Json(create_station_request): Json<CreateStationRequest>,
) -> Result<StatusCode, AppError> {
    // Autorización: únicamente Admin y Operator.
    match payload.role {
        PASETORole::Admin | PASETORole::Operator => {}
        PASETORole::Viewer => return Err(AppError::Authorization),
    }

    let client = reqwest::Client::builder()
        .user_agent("weather_api/1.0 (mi-correo@dominio.com)")
        .timeout(std::time::Duration::from_secs(10))
        .build()?;

    let url = format!(
        "https://nominatim.openstreetmap.org/reverse?lat={}&lon={}&format=jsonv2",
        create_station_request.lat, create_station_request.lon
    );

    let osm_response = client
        .get(url)
        .send()
        .await?
        .error_for_status()?
        .json::<OSMLocation>()
        .await?;

    let location_id = Uuid::now_v7();
    let station_id = Uuid::now_v7();

    let mut tx = app_state.pg_pool.begin().await?;

    sqlx::query(
        "INSERT INTO locations(id, addr, lat, lon)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(location_id)
    .bind(osm_response.display_name)
    .bind(osm_response.lat)
    .bind(osm_response.lon)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "INSERT INTO stations(id, location_id, code, name)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(station_id)
    .bind(location_id)
    .bind(create_station_request.code)
    .bind(create_station_request.name)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(StatusCode::CREATED)
}


pub async fn create_device(
    State(app_state): State<AppState>,
    payload: PASETOPayLoad,
    Json(create_device_request): Json<CreateDeviceRequest>,
) -> Result<(StatusCode, Json<CreateDeviceResponse>), AppError> {

    match payload.role {
        PASETORole::Admin | PASETORole::Operator => {}
        PASETORole::Viewer => return Err(AppError::Authorization),
    }

    let mut random_bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut random_bytes);

    let api_key = hex::encode(random_bytes);

    let mut hasher = Sha256::new();
    hasher.update(api_key.as_bytes());
    let api_key_hash = hex::encode(hasher.finalize());

    let device_id = Uuid::now_v7();

    let mut tx = app_state.pg_pool.begin().await?;

    let station_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1
            FROM stations
            WHERE id = $1 AND is_active = TRUE
        )"
    )
    .bind(create_device_request.station_id)
    .fetch_one(&mut *tx)
    .await?;

    if !station_exists {
        return Err(AppError::Database(sqlx::Error::RowNotFound));
    }

    sqlx::query(
        "INSERT INTO devices (
            id,
            station_id,
            serial_number,
            firmware_version,
            api_key_hash,
            status,
            installed_at
        )
        VALUES ($1, $2, $3, $4, $5, 'active', NOW())"
    )
    .bind(device_id)
    .bind(create_device_request.station_id)
    .bind(create_device_request.serial_number.clone())
    .bind(create_device_request.firmware_version)
    .bind(api_key_hash)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    // Devolvemos la API key original únicamente en esta respuesta.
    let response = CreateDeviceResponse {
        id: device_id,
        serial_number: create_device_request.serial_number,
        api_key,
    };

    Ok((StatusCode::CREATED, Json(response)))
}


use axum::{
    extract::FromRequestParts,
    http::{header, request::Parts},
};

impl FromRequestParts<AppState> for PASETOPayLoad {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or(AppError::Authentication)?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or(AppError::Authentication)?;

        let payload = validate_public::<PASETOPayLoad>(&state.key_pair.public, token)
            .map_err(|_| AppError::Authentication)?;

        Ok(payload)
    }
}
