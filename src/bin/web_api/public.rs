use crate::common::AppState;

use axum::http::{HeaderMap, header, StatusCode};
use axum::extract::{Json, State, Path, Query};

use pasetors::claims::Claims;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;
use validator::Validate;
use serde_json::{Value, json};

use weather_api::prelude::*;

#[doc = include_str!("../../../docs/register.md")]
pub async fn register(
    State(app_state): State<AppState>,
    Json(sign_in_request): Json<RegisterReq>,
) -> Result<StatusCode, AppError> {
    sign_in_request.validate()?;

    let password_hash = pass_hash(sign_in_request.password).await?;

    sqlx::query("INSERT INTO users(id, name, email, pass_hash, role) VALUES ($1, $2, $3, $4, $5)")
        .bind(Uuid::now_v7())
        .bind(sign_in_request.name)
        .bind(sign_in_request.email)
        .bind(password_hash)
        .bind(SQLRole::Viewer)
        .execute(&app_state.pg_pool)
        .await?;

    Ok(StatusCode::CREATED)
}

#[doc = include_str!("../../../docs/log_in.md")]
pub async fn log_in(
    State(app_state): State<AppState>,
    Json(login_request): Json<LoginReq>,
) -> Result<Json<Value>, AppError> {
    login_request.validate()?;

    let identifier = login_request.identifier.trim();

    let user: SQLUser = sqlx::query_as(
        "
        SELECT name, pass_hash, role 
        FROM users 
        WHERE email = $1 OR name = $1
        ",
    )
    .bind(identifier)
    .fetch_optional(&app_state.pg_pool)
    .await?
    .ok_or(AppError::Authentication)?;

    verify_password(login_request.password, user.pass_hash).await?;

    let payload = PASETOPayLoad {
        name: user.name,
        role: user.role.into(),
    };

    let claims = Claims::try_from(payload)?;
    let token = generate_public(&app_state.key_pair.secret, &claims)?;

    Ok(Json(json!({"access_token": token})))
}

pub async fn get_nearest_station(
    State(app_state): State<AppState>,
    Query(query): Query<NearestStationReq>,
) -> Result<Json<SQLNearestStation>, AppError> {
    query.validate()?;

    let nearest: SQLNearestStation = sqlx::query_as(
        "
        SELECT 
            s.id,
            s.code,
            s.name,
            (
                6371.0 * acos(
                    LEAST(1.0, GREATEST(-1.0,
                        cos(radians($1)) * cos(radians(l.lat)) *
                        cos(radians(l.lon) - radians($2)) +
                        sin(radians($1)) * sin(radians(l.lat))
                    ))
                )
            ) AS distance_km,
            l.addr,
            l.lat,
            l.lon
        FROM stations s
        INNER JOIN locations l ON s.location_id = l.id
        WHERE s.is_active = TRUE
        ORDER BY distance_km ASC
        LIMIT 1
        ",
    )
    .bind(query.lat)
    .bind(query.lon)
    .fetch_optional(&app_state.pg_pool)
    .await?
    .ok_or(AppError::Internal("No active stations found".into()))?;

    Ok(Json(nearest))
}

pub async fn weather_report(
    State(app_state): State<AppState>,
    Path(station_id): Path<Uuid>,
) -> Result<Json<WeatherReport>, AppError> {
    let station: SQLStation = sqlx::query_as(
        "
        SELECT 
            s.id AS station_id,
            s.code,
            s.name,
            l.addr,
            l.lat,
            l.lon
        FROM stations s
        INNER JOIN locations l ON s.location_id = l.id
        WHERE s.id = $1
          AND s.is_active = TRUE
        ",
    )
    .bind(station_id)
    .fetch_optional(&app_state.pg_pool)
    .await?
    .ok_or(AppError::Internal("Station not found or inactive".into()))?;

    let logs: Vec<Log> = sqlx::query_as(
        "
        SELECT 
            lg.timestamp,
            lg.temp,
            lg.hum,
            lg.air_q
        FROM logs lg
        INNER JOIN devices d ON lg.device_id = d.id
        WHERE d.station_id = $1
          AND lg.timestamp >= NOW() - INTERVAL '10 hours'
        ORDER BY lg.timestamp DESC
        ",
    )
    .bind(station.id)
    .fetch_all(&app_state.pg_pool)
    .await?;

    let report = WeatherReport {
        station: StationInfo {
            id: station.id,
            code: station.code,
            name: station.name,
            location: station.location,
        },
        logs,
    };

    Ok(Json(report))
}

pub async fn export_station_logs(
    State(app_state): State<AppState>,
    Path(station_id): Path<Uuid>,
    Json(req): Json<ExportLogsReq>,
) -> Result<(StatusCode, HeaderMap, Vec<u8>), AppError> {
    let now = OffsetDateTime::now_utc();

    let start_date = match req.date_range {
        DateRange::Today => now - Duration::days(1),
        DateRange::ThisWeek => now - Duration::weeks(1),
        DateRange::ThisMonth => now - Duration::days(30),
        DateRange::All => time::macros::datetime!(2000-01-01 00:00:00.0 UTC),
    };

    let station_code: String = sqlx::query_scalar("SELECT code FROM stations WHERE id = $1")
        .bind(station_id)
        .fetch_optional(&app_state.pg_pool)
        .await?
        .ok_or(AppError::Internal("Station not found".into()))?;

    let logs: Vec<SQLExportLogRow> = sqlx::query_as(
        "
        SELECT 
            d.serial_number,
            lg.timestamp,
            lg.temp,
            lg.hum,
            lg.air_q
        FROM logs lg
        INNER JOIN devices d ON lg.device_id = d.id
        WHERE d.station_id = $1
          AND lg.timestamp >= $2
        ORDER BY lg.timestamp ASC
        ",
    )
    .bind(station_id)
    .bind(start_date)
    .fetch_all(&app_state.pg_pool)
    .await?;

    // Delegación limpia al módulo de exportación
    let body = match req.format {
        ExportFormat::Csv => export_to_csv(
            &logs,
            &["serial_number", "timestamp", "temp", "hum", "air_q"],
        )?,
        ExportFormat::Json => export_to_json(&logs)?,
        ExportFormat::Ndjson => export_to_ndjson(&logs)?,
    };

    let filename = format!(
        "attachment; filename=\"logs_{}.{}\"",
        station_code,
        req.format.extension()
    );

    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        req.format.content_type().parse().unwrap(),
    );
    headers.insert(
        header::CONTENT_DISPOSITION,
        header::HeaderValue::from_str(&filename)
            .map_err(|_| AppError::Internal("invalid station code in header".into()))?,
    );

    Ok((StatusCode::OK, headers, body))
}
