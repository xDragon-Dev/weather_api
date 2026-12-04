use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(sqlx::Type)]
#[sqlx(type_name = "user_role")]
#[sqlx(rename_all = "lowercase")]
pub enum SQLRole {
    Admin,
    Operator,
    Viewer,
}

#[derive(sqlx::FromRow)]
pub struct SQLUser {
    pub name: String,
    pub pass_hash: String,
    pub role: SQLRole,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Location {
    pub addr: String,
    pub lat: f64,
    pub lon: f64,
}

#[derive(sqlx::FromRow)]
pub struct SQLStation {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    #[sqlx(flatten)]
    pub location: Location,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct SQLStationSummary {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub is_active: bool,
    #[sqlx(flatten)]
    pub location: Location,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct SQLDeviceSummary {
    pub id: Uuid,
    pub serial_number: String,
    pub firmware_version: Option<String>,
    pub status: DeviceStatus,
    #[serde(with = "time::serde::rfc3339")]
    pub installed_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339::option")]
    pub retired_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub last_heartbeat: Option<OffsetDateTime>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Log {
    #[serde(with = "time::serde::rfc3339")]
    pub timestamp: OffsetDateTime,
    pub temp: f32,
    pub hum: f32,
    pub air_q: f32,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct SQLExportLogRow {
    pub serial_number: String,
    #[serde(with = "time::serde::rfc3339")]
    pub timestamp: OffsetDateTime,
    pub temp: f32,
    pub hum: f32,
    pub air_q: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "device_status", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum DeviceStatus {
    Active,
    Maintenance,
    Retired,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct SQLNearestStation {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub distance_km: f64,
    #[sqlx(flatten)]
    pub location: Location,
}

use crate::paseto::PASETORole;

impl From<SQLRole> for PASETORole {
    fn from(value: SQLRole) -> Self {
        match value {
            SQLRole::Admin => PASETORole::Admin,
            SQLRole::Operator => PASETORole::Operator,
            SQLRole::Viewer => PASETORole::Viewer,
        }
    }
}

impl From<PASETORole> for SQLRole {
    fn from(value: PASETORole) -> Self {
        match value {
            PASETORole::Admin => SQLRole::Admin,
            PASETORole::Operator => SQLRole::Operator,
            PASETORole::Viewer => SQLRole::Viewer,
        }
    }
}
