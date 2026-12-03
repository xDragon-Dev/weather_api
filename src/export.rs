use serde::Serialize;

#[derive(Debug)]
pub enum ExportError {
    Csv(csv::Error),
    Json(serde_json::Error),
    Flush,
}

impl std::fmt::Display for ExportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExportError::Csv(e) => write!(f, "CSV export error: {}", e),
            ExportError::Json(e) => write!(f, "JSON export error: {}", e),
            ExportError::Flush => write!(f, "Failed to flush export buffer"),
        }
    }
}

impl std::error::Error for ExportError {}

pub fn export_to_csv<T: Serialize>(
    items: &[T],
    fallback_headers: &[&str],
) -> Result<Vec<u8>, ExportError> {
    let mut writer = csv::Writer::from_writer(Vec::new());

    if items.is_empty() {
        writer
            .write_record(fallback_headers)
            .map_err(ExportError::Csv)?;
    } else {
        for item in items {
            writer.serialize(item).map_err(ExportError::Csv)?;
        }
    }

    writer.into_inner().map_err(|_| ExportError::Flush)
}

pub fn export_to_json<T: Serialize>(items: &[T]) -> Result<Vec<u8>, ExportError> {
    serde_json::to_vec_pretty(items).map_err(ExportError::Json)
}

pub fn export_to_ndjson<T: Serialize>(items: &[T]) -> Result<Vec<u8>, ExportError> {
    let mut buffer = Vec::new();
    for item in items {
        serde_json::to_writer(&mut buffer, item).map_err(ExportError::Json)?;
        buffer.push(b'\n');
    }
    Ok(buffer)
}
