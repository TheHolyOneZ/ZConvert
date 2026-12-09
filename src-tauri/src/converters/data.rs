use crate::converters::Request;
use crate::detect::Format;
use crate::error::AppError;

fn failed(e: impl std::fmt::Display) -> AppError {
    AppError::ConversionFailed(e.to_string())
}

pub fn convert(request: &Request) -> Result<(), AppError> {
    match (request.from, request.to) {
        (Format::Csv, Format::Json) => csv_to_json(request),
        (Format::Json, Format::Csv) => json_to_csv(request),
        (from, to) => Err(AppError::UnsupportedConversion {
            from: from.display_name().into(),
            to: to.display_name().into(),
        }),
    }
}

fn csv_to_json(request: &Request) -> Result<(), AppError> {
    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .from_path(&request.input)
        .map_err(failed)?;

    let headers: Vec<String> = reader
        .headers()
        .map_err(failed)?
        .iter()
        .map(|h| h.trim_start_matches('\u{feff}').to_string())
        .collect();

    let mut records = Vec::new();
    for result in reader.records() {
        let record = result.map_err(failed)?;
        let obj: serde_json::Map<String, serde_json::Value> = headers
            .iter()
            .zip(record.iter())
            .map(|(k, v)| (k.clone(), serde_json::Value::String(v.to_string())))
            .collect();
        records.push(serde_json::Value::Object(obj));
    }

    let json = serde_json::to_string_pretty(&records).map_err(failed)?;
    std::fs::write(&request.output, json)?;
    Ok(())
}

fn json_to_csv(request: &Request) -> Result<(), AppError> {
    let content = std::fs::read_to_string(&request.input)?;
    let value: serde_json::Value = serde_json::from_str(content.trim_start_matches('\u{feff}'))
        .map_err(|e| AppError::ConversionFailed(format!("This is not valid JSON: {e}")))?;
    let rows = match value {
        serde_json::Value::Array(rows) => rows,
        serde_json::Value::Object(_) => vec![value],
        _ => {
            return Err(AppError::ConversionFailed(
                "The JSON needs to be a list of objects to become a table.".into(),
            ))
        }
    };

    let mut headers: Vec<String> = Vec::new();
    for row in &rows {
        if let Some(obj) = row.as_object() {
            for key in obj.keys() {
                if !headers.contains(key) {
                    headers.push(key.clone());
                }
            }
        }
    }
    if headers.is_empty() {
        return Err(AppError::ConversionFailed(
            "The JSON needs to be a list of objects to become a table.".into(),
        ));
    }

    let mut writer = csv::Writer::from_path(&request.output).map_err(failed)?;
    writer.write_record(&headers).map_err(failed)?;
    for row in &rows {
        let Some(obj) = row.as_object() else { continue };
        let cells: Vec<String> = headers
            .iter()
            .map(|k| match obj.get(k) {
                Some(serde_json::Value::String(s)) => s.clone(),
                Some(serde_json::Value::Null) | None => String::new(),
                Some(other) => other.to_string(),
            })
            .collect();
        writer.write_record(&cells).map_err(failed)?;
    }
    writer.flush().map_err(failed)?;
    Ok(())
}
