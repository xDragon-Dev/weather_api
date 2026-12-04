use crate::common::AppState;

use time::OffsetDateTime;

use axum::{
    Json,
    extract::{FromRequestParts, Path, Query, State},
    http::{HeaderMap, StatusCode, header, request::Parts},
    response::{IntoResponse, Response},
};

use pasetors::claims::Claims;
use sha2::{Digest, Sha256};
use uuid::Uuid;
use validator::Validate;

use weather_api::prelude::*;

pub async fn register_log(
    State(app_state): State<AppState>,
    headers: HeaderMap,
    Json(register_log_request): Json<RegisterLogReq>,
) -> Result<StatusCode, AppError> {
    let api_key = headers
        .get("x-api-key")
        .and_then(|v| v.to_str().ok())
        .ok_or(AppError::Authentication)?;

    let mut hasher = Sha256::new();
    hasher.update(api_key.as_bytes());
    let api_key_hash = hex::encode(hasher.finalize());

    let device_id: Uuid =
        sqlx::query_scalar("SELECT id FROM devices WHERE api_key_hash = $1 AND status = 'active'")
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

pub async fn create_station(
    State(app_state): State<AppState>,
    caller: PASETOPayLoad,
    Json(create_station_req): Json<CreateStationReq>,
) -> Result<StatusCode, AppError> {
    // Autorización: únicamente Admin y Operator.
    match caller.role {
        PASETORole::Admin => {}
        _ => return Err(AppError::Authorization),
    }

    let location = reverse_geo(create_station_req.lat, create_station_req.lon).await?;

    let location_id = Uuid::now_v7();
    let station_id = Uuid::now_v7();

    let mut tx = app_state.pg_pool.begin().await?;

    sqlx::query(
        "INSERT INTO locations(id, addr, lat, lon)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(location_id)
    .bind(location.display_name)
    .bind(location.lat)
    .bind(location.lon)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "INSERT INTO stations(id, location_id, code, name)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(station_id)
    .bind(location_id)
    .bind(create_station_req.code)
    .bind(create_station_req.name)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(StatusCode::CREATED)
}

pub async fn delete_station(
    State(app_state): State<AppState>,
    caller: PASETOPayLoad,
    Path(station_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    if !matches!(caller.role, PASETORole::Admin) {
        return Err(AppError::Authorization);
    }

    let result =
        sqlx::query("UPDATE stations SET is_active = FALSE WHERE id = $1 AND is_active = TRUE")
            .bind(station_id)
            .execute(&app_state.pg_pool)
            .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::Internal(
            "Station not found or already inactive".into(),
        ));
    }

    sqlx::query(
        "UPDATE devices SET status = 'retired', retired_at = NOW() WHERE station_id = $1 AND status != 'retired'"
    )
    .bind(station_id)
    .execute(&app_state.pg_pool)
    .await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn update_station(
    State(app_state): State<AppState>,
    caller: PASETOPayLoad,
    Path(station_id): Path<Uuid>,
    Json(req): Json<UpdateStationReq>,
) -> Result<StatusCode, AppError> {
    // 1. Verificar permisos: Admin u Operator
    if !matches!(caller.role, PASETORole::Admin | PASETORole::Operator) {
        return Err(AppError::Authorization);
    }

    // 2. Validar rangos y longitudes
    req.validate()?;

    // 3. Validar que lat y lon vengan juntos o ninguno
    let new_coords = match (req.lat, req.lon) {
        (Some(lat), Some(lon)) => Some((lat, lon)),
        (None, None) => None,
        _ => {
            return Err(AppError::Internal(
                "Both lat and lon must be provided together".into(),
            ));
        }
    };

    // Si no enviaron ningún campo para modificar, no hacemos queries innecesarias
    if req.code.is_none() && req.name.is_none() && req.is_active.is_none() && new_coords.is_none() {
        return Ok(StatusCode::NO_CONTENT);
    }

    // 4. Si hay nuevas coordenadas, resolvemos la dirección ANTES de abrir la transacción en BD
    // (así no mantenemos bloqueada una conexión de Postgres mientras responde Nominatim)
    let resolved_geo = if let Some((lat, lon)) = new_coords {
        let geo = reverse_geo(lat, lon)
            .await
            .map_err(|_| AppError::Internal("Reverse geocoding failed".into()))?;
        Some(geo)
    } else {
        None
    };

    // 5. Ejecutar cambios en transacción
    let mut tx = app_state.pg_pool.begin().await?;

    let location_id: Option<Uuid> = sqlx::query_scalar(
        "
        UPDATE stations
        SET 
            code = COALESCE($1, code),
            name = COALESCE($2, name),
            is_active = COALESCE($3, is_active)
        WHERE id = $4
        RETURNING location_id
        ",
    )
    .bind(req.code)
    .bind(req.name)
    .bind(req.is_active)
    .bind(station_id)
    .fetch_optional(&mut *tx)
    .await?;

    let Some(location_id) = location_id else {
        return Err(AppError::Internal("Station not found".into()));
    };

    // 6. Si se enviaron nuevas coordenadas, actualizar la tabla `locations` asociada
    if let Some(geo) = resolved_geo {
        sqlx::query(
            "
            UPDATE locations
            SET addr = $1, lat = $2, lon = $3
            WHERE id = $4
            ",
        )
        .bind(geo.display_name)
        .bind(geo.lat)
        .bind(geo.lon)
        .bind(location_id)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn create_device(
    State(app_state): State<AppState>,
    Path(station_id): Path<Uuid>,
    caller: PASETOPayLoad,
    Json(create_device_request): Json<CreateDeviceReq>,
) -> Result<(StatusCode, Json<CreateDeviceRes>), AppError> {
    match caller.role {
        PASETORole::Admin | PASETORole::Operator => {}
        PASETORole::Viewer => return Err(AppError::Authorization),
    }

    let (plain_key, key_hash) = generate_api_key_pair();

    let device_id = Uuid::now_v7();

    let mut tx = app_state.pg_pool.begin().await?;

    let station_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1
            FROM stations
            WHERE id = $1 AND is_active = TRUE
        )",
    )
    .bind(station_id)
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
        VALUES ($1, $2, $3, $4, $5, 'active', NOW())",
    )
    .bind(device_id)
    .bind(station_id)
    .bind(create_device_request.serial_number.clone())
    .bind(create_device_request.firmware_version)
    .bind(key_hash)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    // Devolvemos la API key original únicamente en esta respuesta.
    let response = CreateDeviceRes {
        id: device_id,
        serial_number: create_device_request.serial_number,
        api_key: plain_key,
    };

    Ok((StatusCode::CREATED, Json(response)))
}

pub async fn delete_device(
    State(app_state): State<AppState>,
    caller: PASETOPayLoad,
    Path(device_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    // 1. Verificar permisos: Admin u Operator
    if !matches!(caller.role, PASETORole::Admin | PASETORole::Operator) {
        return Err(AppError::Authorization);
    }

    // 2. Retirar el dispositivo (Soft Delete)
    let result = sqlx::query(
        "
        UPDATE devices 
        SET status = 'retired', 
            retired_at = NOW() 
        WHERE id = $1 
          AND status != 'retired'
        ",
    )
    .bind(device_id)
    .execute(&app_state.pg_pool)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::Internal(
            "Device not found or already retired".into(),
        ));
    }

    Ok(StatusCode::NO_CONTENT)
}

pub async fn update_device(
    State(app_state): State<AppState>,
    caller: PASETOPayLoad,
    Path(device_id): Path<Uuid>,
    Json(req): Json<UpdateDeviceReq>,
) -> Result<Response, AppError> {
    if !matches!(caller.role, PASETORole::Admin | PASETORole::Operator) {
        return Err(AppError::Authorization);
    }

    let rotate = req.rotate_api_key.unwrap_or(false);

    if req.station_id.is_none()
        && req.serial_number.is_none()
        && req.firmware_version.is_none()
        && req.status.is_none()
        && !rotate
    {
        return Ok(StatusCode::NO_CONTENT.into_response());
    }

    if let Some(new_station_id) = req.station_id {
        let station_active: bool =
            sqlx::query_scalar("SELECT is_active FROM stations WHERE id = $1")
                .bind(new_station_id)
                .fetch_optional(&app_state.pg_pool)
                .await?
                .ok_or(AppError::Internal("Target station not found".into()))?;

        if !station_active {
            return Err(AppError::Internal(
                "Cannot assign device to an inactive station".into(),
            ));
        }
    }

    let (new_plain_key, new_key_hash) = if rotate {
        let (plain, hash) = generate_api_key_pair();
        (Some(plain), Some(hash))
    } else {
        (None, None)
    };

    let result = sqlx::query(
        "
        UPDATE devices
        SET
            station_id = COALESCE($1, station_id),
            serial_number = COALESCE($2, serial_number),
            firmware_version = COALESCE($3, firmware_version),
            status = COALESCE($4, status),
            api_key_hash = COALESCE($5, api_key_hash),
            retired_at = CASE
                WHEN $4 = 'retired' THEN NOW()
                WHEN $4 IN ('active', 'maintenance') THEN NULL
                ELSE retired_at
            END
        WHERE id = $6
        ",
    )
    .bind(req.station_id)
    .bind(req.serial_number)
    .bind(req.firmware_version)
    .bind(req.status)
    .bind(new_key_hash)
    .bind(device_id)
    .execute(&app_state.pg_pool)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::Internal("Device not found".into()));
    }

    if let Some(api_key) = new_plain_key {
        Ok((
            StatusCode::OK,
            Json(UpdateDeviceRes {
                api_key: Some(api_key),
            }),
        )
            .into_response())
    } else {
        Ok(StatusCode::NO_CONTENT.into_response())
    }
}

pub async fn create_user(
    State(app_state): State<AppState>,
    caller: PASETOPayLoad, // <-- Axum valida el token PASETO automáticamente
    Json(req): Json<CreateUserReq>,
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

    let password_hash = pass_hash(req.password).await?;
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

pub async fn delete_own_account(
    State(app_state): State<AppState>,
    caller: PASETOPayLoad,
    Json(req): Json<DeleteAccountReq>,
) -> Result<StatusCode, AppError> {
    req.validate()?;

    // 1. Obtener el hash actual del usuario autenticado
    let pass_hash: String = sqlx::query_scalar("SELECT pass_hash FROM users WHERE name = $1")
        .bind(&caller.name)
        .fetch_optional(&app_state.pg_pool)
        .await?
        .ok_or(AppError::Authentication)?;

    // 2. Verificar que la contraseña ingresada sea correcta
    verify_password(req.password, pass_hash).await?;

    // 3. (Opcional pero recomendado) Evitar que se borre el último Admin del sistema
    if matches!(caller.role, PASETORole::Admin) {
        let admin_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE role = 'admin'")
                .fetch_one(&app_state.pg_pool)
                .await?;

        if admin_count <= 1 {
            return Err(AppError::Internal(
                "Cannot delete the last remaining admin account".into(),
            ));
        }
    }

    // 4. Eliminar el usuario
    sqlx::query("DELETE FROM users WHERE name = $1")
        .bind(&caller.name)
        .execute(&app_state.pg_pool)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn update_own_profile(
    State(app_state): State<AppState>,
    caller: PASETOPayLoad,
    Json(req): Json<UpdateProfileReq>,
) -> Result<Json<UpdateProfileRes>, AppError> {
    req.validate()?;

    // Validar explícitamente que si mandaron new_password, también venga confirm_new_password
    if req.new_password.is_some() && req.confirm_new_password.is_none() {
        return Err(AppError::Internal(
            "Password confirmation is required".into(),
        ));
    }

    // 1. Buscar hash actual y rol del usuario autenticado
    let user: SQLUser = sqlx::query_as("SELECT name, pass_hash, role FROM users WHERE name = $1")
        .bind(&caller.name)
        .fetch_optional(&app_state.pg_pool)
        .await?
        .ok_or(AppError::Authentication)?;

    // 2. Verificar contraseña actual antes de permitir cualquier cambio
    verify_password(req.current_password, user.pass_hash).await?;

    // 3. Si envió nueva contraseña, calcular su hash (en spawn_blocking si es Argon2/bcrypt)
    let new_pass_hash = match req.new_password {
        Some(new_pass) => Some(pass_hash(new_pass).await?),
        None => None,
    };

    // 4. Actualizar solo los campos enviados usando COALESCE y recuperar el name final
    let updated_name: String = sqlx::query_scalar(
        "
        UPDATE users
        SET
            name = COALESCE($1, name),
            email = COALESCE($2, email),
            pass_hash = COALESCE($3, pass_hash)
        WHERE name = $4
        RETURNING name
        ",
    )
    .bind(req.name.as_deref().map(str::trim))
    .bind(req.email.as_deref().map(str::trim))
    .bind(new_pass_hash)
    .bind(&caller.name)
    .fetch_one(&app_state.pg_pool)
    .await?;

    // 5. Generar un nuevo token PASETO (indispensable si cambió `name` porque es el `sub`)
    let payload = PASETOPayLoad {
        name: updated_name,
        role: user.role.into(),
    };

    let claims = Claims::try_from(payload)?;
    let token = generate_public(&app_state.key_pair.secret, &claims)?;

    Ok(Json(UpdateProfileRes {
        access_token: token,
    }))
}

pub async fn list_stations(
    State(app_state): State<AppState>,
    _caller: PASETOPayLoad,
    Query(query): Query<ListStationsQuery>,
) -> Result<Json<Vec<SQLStationSummary>>, AppError> {
    let search_pattern = query
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s));

    let stations: Vec<SQLStationSummary> = sqlx::query_as(
        "
        SELECT 
            s.id,
            s.code,
            s.name,
            s.is_active,
            l.addr,
            l.lat,
            l.lon
        FROM stations s
        INNER JOIN locations l ON s.location_id = l.id
        WHERE ($1::TEXT IS NULL 
               OR s.name ILIKE $1 
               OR s.code ILIKE $1 
               OR l.addr ILIKE $1)
        ORDER BY s.name ASC
        ",
    )
    .bind(search_pattern)
    .fetch_all(&app_state.pg_pool)
    .await?;

    Ok(Json(stations))
}

pub async fn list_station_devices(
    State(app_state): State<AppState>,
    _caller: PASETOPayLoad,
    Path(station_id): Path<Uuid>,
) -> Result<Json<Vec<SQLDeviceSummary>>, AppError> {
    // Verificar que la estación exista para devolver 404/error claro en vez de lista vacía engañosa
    let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM stations WHERE id = $1)")
        .bind(station_id)
        .fetch_one(&app_state.pg_pool)
        .await?;

    if !exists {
        return Err(AppError::Internal("Station not found".into()));
    }

    let devices: Vec<SQLDeviceSummary> = sqlx::query_as(
        "
        SELECT 
            id,
            serial_number,
            firmware_version,
            status,
            installed_at,
            retired_at,
            last_heartbeat
        FROM devices
        WHERE station_id = $1
        ORDER BY installed_at DESC
        ",
    )
    .bind(station_id)
    .fetch_all(&app_state.pg_pool)
    .await?;

    Ok(Json(devices))
}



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
