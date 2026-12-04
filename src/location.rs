use serde::Deserialize;
use std::time::Duration;

#[derive(Deserialize)]
pub struct Location {
    pub display_name: String,
    #[serde(deserialize_with = "string_to_f64")]
    pub lat: f64,
    #[serde(deserialize_with = "string_to_f64")]
    pub lon: f64,
}

fn string_to_f64<'de, D>(deserializer: D) -> Result<f64, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = String::deserialize(deserializer)?;
    value.parse().map_err(serde::de::Error::custom)
}

pub async fn reverse_geo(lat: f64, lon: f64) -> Result<Location, reqwest::Error> {
    let client = reqwest::Client::builder()
        .user_agent("weather_api/1.0")
        .timeout(Duration::from_secs(10))
        .build()?;

    let url = format!(
        "https://nominatim.openstreetmap.org/reverse?lat={}&lon={}&format=jsonv2",
        lat, lon
    );

    let location = client
        .get(url)
        .send()
        .await?
        .error_for_status()?
        .json::<Location>()
        .await?;

    Ok(location)
}
