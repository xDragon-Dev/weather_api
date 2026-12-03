use serde::Serialize;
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

#[derive(Debug, sqlx::FromRow)]
pub struct SQLStationWithLocation {
    pub station_id: Uuid,
    pub code: String,
    pub name: String,
    #[sqlx(flatten)]
    pub location: Location,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Log {
    #[serde(with = "time::serde::rfc3339")]
    pub timestamp: OffsetDateTime,
    pub temp: f32,
    pub hum: f32,
    pub air_q: f32,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct SQLogRow {
    pub serial_number: String,
    #[serde(with = "time::serde::rfc3339")]
    pub timestamp: OffsetDateTime,
    pub temp: f32,
    pub hum: f32,
    pub air_q: f32,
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
