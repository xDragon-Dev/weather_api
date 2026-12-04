use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;
use uuid::Uuid;
use validator::{Validate, ValidationError};

static USERNAME_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-zA-Z][a-zA-Z0-9_]{2,29}$").unwrap());

fn strong_password(password: &str) -> Result<(), ValidationError> {
    if !(8..=64).contains(&password.chars().count()) {
        return Err(ValidationError::new("weak_password")
            .with_message("Password must be between 8 and 64 characters long".into()));
    }

    let has_lowercase = password.chars().any(|c| c.is_lowercase());
    let has_uppercase = password.chars().any(|c| c.is_uppercase());
    let has_numeric = password.chars().any(|c| c.is_numeric());
    let has_special = password.chars().any(|c| "!@#$%^&*_-+=".contains(c));

    if !has_lowercase || !has_uppercase || !has_numeric || !has_special {
        return Err(ValidationError::new("weak_password").with_message(
            "Password must contain uppercase, lowercase, numeric and special characters".into(),
        ));
    }

    if password
        .chars()
        .any(|c| !c.is_alphanumeric() && !"!@#$%^&*_-+=".contains(c))
    {
        return Err(ValidationError::new("invalid_characters")
            .with_message("Allowed special characters are: !@#$%^&*_-+=".into()));
    }
    Ok(())
}

#[derive(Serialize, Deserialize, Validate)]
pub struct RegisterReq {
    #[validate(regex(path = *USERNAME_REGEX, message = "Invlaid Username"))]
    pub name: String,
    #[validate(email(message = "Invalid email"))]
    pub email: String,
    #[validate(custom(function = "strong_password"))]
    pub password: String,
    #[validate(must_match(other = password, message = "Passwords do not match"))]
    pub confirm_password: String,
}

#[derive(Deserialize, Validate)]
pub struct CreateUserReq {
    #[validate(regex(path = *USERNAME_REGEX, message = "Invalid username"))]
    pub name: String,
    #[validate(email(message = "Invalid email"))]
    pub email: String,
    #[validate(custom(function = "strong_password"))]
    pub password: String,
    #[validate(must_match(other = "password", message = "Passwords do not match"))]
    pub confirm_password: String,
    pub role: crate::paseto::PASETORole,
}

#[derive(Validate, Deserialize)]
pub struct LoginReq {
    pub identifier: String,
    #[validate(length(min = 1, message = "Password is required"))]
    pub password: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct NearestStationReq {
    #[validate(range(min = -90.0, max = 90.0, message = "Invalid latitude"))]
    pub lat: f64,
    #[validate(range(min = -180.0, max = 180.0, message = "Invalid longitude"))]
    pub lon: f64,
}

#[derive(Deserialize)]
pub enum DateRange {
    Today,
    ThisWeek,
    ThisMonth,
    All,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportFormat {
    Csv,
    Json,
    Ndjson,
}

impl ExportFormat {
    pub fn content_type(&self) -> &'static str {
        match self {
            ExportFormat::Csv => "text/csv; charset=utf-8",
            ExportFormat::Json => "application/json; charset=utf-8",
            ExportFormat::Ndjson => "application/x-ndjson; charset=utf-8",
        }
    }

    pub fn extension(&self) -> &'static str {
        match self {
            ExportFormat::Csv => "csv",
            ExportFormat::Json => "json",
            ExportFormat::Ndjson => "ndjson",
        }
    }
}

#[derive(Deserialize)]
pub struct ExportLogsReq {
    pub date_range: DateRange,
    pub format: ExportFormat,
}

#[derive(Deserialize)]
pub struct RegisterLogReq {
    pub temp: f32,
    pub hum: f32,
    pub air_q: f32,
}

#[derive(Serialize)]
pub struct StationInfo {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    //Location sirve tanto para sqlx_row como http_response
    pub location: crate::sql_types::Location,
}

#[derive(Serialize)]
pub struct WeatherReport {
    pub station: StationInfo,
    //Log sirve tanto para sqlx_row como http_response
    pub logs: Vec<crate::sql_types::Log>,
}

#[derive(Deserialize)]
pub struct CreateStationReq {
    pub code: String,
    pub name: String,
    pub lat: f64,
    pub lon: f64,
}

#[derive(Deserialize)]
pub struct CreateDeviceReq {
    pub serial_number: String,
    pub firmware_version: Option<String>,
}

#[derive(Serialize)]
pub struct CreateDeviceRes {
    pub id: Uuid,
    pub serial_number: String,
    pub api_key: String,
}

#[derive(Deserialize, Validate)]
pub struct UpdateStationReq {
    pub code: Option<String>,
    pub name: Option<String>,
    pub is_active: Option<bool>,
    #[validate(range(min = -90.0, max = 90.0, message = "Invalid latitude"))]
    pub lat: Option<f64>,
    #[validate(range(min = -180.0, max = 180.0, message = "Invalid longitude"))]
    pub lon: Option<f64>,
}

#[derive(Deserialize)]
pub struct UpdateDeviceReq {
    pub station_id: Option<Uuid>,
    pub serial_number: Option<String>,
    pub firmware_version: Option<String>,
    pub status: Option<crate::sql_types::DeviceStatus>,
    pub rotate_api_key: Option<bool>,
}

#[derive(Serialize)]
pub struct UpdateDeviceRes {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
}

#[derive(Deserialize, Validate)]
pub struct DeleteAccountReq {
    #[validate(length(min = 1, message = "Password is required"))]
    pub password: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateProfileReq {
    #[validate(length(min = 1, message = "Current password is required"))]
    pub current_password: String,

    #[validate(regex(path = *USERNAME_REGEX, message = "Invalid username"))]
    pub name: Option<String>,

    #[validate(email(message = "Invalid email"))]
    pub email: Option<String>,

    #[validate(custom(function = "strong_password"))]
    pub new_password: Option<String>,

    //Error, passwords must match
    pub confirm_new_password: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct UpdateProfileRes {
    pub access_token: String,
}

#[derive(Debug, Deserialize)]
pub struct ListStationsQuery {
    pub search: Option<String>,
}

pub use error::AppError;

pub mod error {
    use axum::response::{IntoResponse, Response};
    use axum::{Json, http::StatusCode};
    use serde_json::json;

    use crate::export::ExportError;

    use argon2::password_hash::Error as Argon2Error;
    use pasetors::errors::Error as PasetoError;
    use reqwest::Error as ReqwestError;

    impl From<sqlx::Error> for AppError {
        fn from(err: sqlx::Error) -> Self {
            if let sqlx::Error::Database(database_err) = &err {
                if database_err.is_unique_violation() {
                    return match database_err.constraint() {
                        Some("users_name_key") => AppError::UserAlreadyExists,
                        Some("users_email_key") => AppError::EmailAlreadyInUse,
                        Some("devices_serial_number_key") => AppError::SerialNumberInUse,
                        _ => AppError::Database(err),
                    };
                }
            }
            AppError::Database(err)
        }
    }

    impl From<Argon2Error> for AppError {
        fn from(value: Argon2Error) -> Self {
            match value {
                Argon2Error::PasswordInvalid => AppError::Authentication,
                _ => AppError::Argon2(value),
            }
        }
    }

    impl From<PasetoError> for AppError {
        fn from(value: PasetoError) -> Self {
            match value {
                PasetoError::TokenValidation
                | PasetoError::TokenFormat
                | PasetoError::ClaimInvalidJson
                | PasetoError::ClaimInvalidUtf8
                | PasetoError::ClaimValidation(_) => AppError::Authorization,
                _ => AppError::Paseto(value),
            }
        }
    }

    impl From<validator::ValidationErrors> for AppError {
        fn from(value: validator::ValidationErrors) -> Self {
            AppError::Validation(value)
        }
    }

    impl From<ExportError> for AppError {
        fn from(value: ExportError) -> Self {
            AppError::Internal(Box::new(value))
        }
    }

    impl From<ReqwestError> for AppError {
        fn from(value: ReqwestError) -> Self {
            AppError::Internal(Box::new(value))
        }
    }

    pub enum AppError {
        UserAlreadyExists,
        EmailAlreadyInUse,
        SerialNumberInUse,

        Authentication,
        Authorization,

        Validation(validator::ValidationErrors),

        Database(sqlx::Error),
        Argon2(Argon2Error),
        Paseto(PasetoError),

        Internal(Box<dyn std::error::Error>),
    }

    impl IntoResponse for AppError {
        fn into_response(self) -> Response {
            let (status_code, error_message) = match self {
                AppError::UserAlreadyExists => {
                    (StatusCode::CONFLICT, String::from("User already exists"))
                }
                AppError::EmailAlreadyInUse => (
                    StatusCode::CONFLICT,
                    String::from("Email is already in use"),
                ),
                AppError::SerialNumberInUse => (
                    StatusCode::CONFLICT,
                    String::from("Serial number is already in use"),
                ),

                AppError::Authentication => (
                    StatusCode::UNAUTHORIZED,
                    String::from("Unable to authenticate"),
                ),
                AppError::Authorization => (
                    StatusCode::UNAUTHORIZED,
                    String::from("Not enough permissions to do this operation"),
                ),

                AppError::Validation(e) => (StatusCode::BAD_REQUEST, e.to_string()),

                AppError::Database(e) => {
                    println!("Database Error: {e}");
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        String::from("Internal server error"),
                    )
                }
                AppError::Argon2(e) => {
                    println!("Argon2 Error: {e}");
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        String::from("Internal server error"),
                    )
                }
                AppError::Paseto(e) => {
                    println!("Paseto Error: {e}");
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        String::from("Internal server error"),
                    )
                }

                AppError::Internal(e) => {
                    println!("Internal: {e}");
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        String::from("Internal server error"),
                    )
                }
            };

            (status_code, Json(json! ({"message": error_message}))).into_response()
        }
    }
}
