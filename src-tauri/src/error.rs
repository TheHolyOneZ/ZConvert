use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("ZConvert can't convert {from} to {to}.")]
    UnsupportedConversion { from: String, to: String },

    #[error("Could not tell what kind of file {0} is.")]
    DetectionFailed(String),

    #[error("{0}")]
    ConversionFailed(String),

    #[error("{}", tool_missing_message(.0))]
    ToolMissing(&'static str),

    #[error("{tool} could not convert this file: {detail}")]
    ToolFailed { tool: &'static str, detail: String },

    #[error("Could not read or write a file: {0}")]
    Io(#[from] std::io::Error),

    #[error("Could not process the image: {0}")]
    Image(#[from] image::ImageError),

    #[error("Could not remove metadata: {0}")]
    MetadataStrip(String),

    #[error("This conversion is no longer running.")]
    JobNotFound(String),

    #[error("Stopped")]
    Cancelled,

    #[error("{0}")]
    Other(String),
}

fn tool_missing_message(tool: &str) -> String {
    match tool {
        "LibreOffice" => {
            "LibreOffice is not installed. Install it from libreoffice.org, then try again.".into()
        }
        "Pandoc" => "Pandoc was not found. Install Pandoc, then try again.".into(),
        other => format!("{other} is not available on this computer."),
    }
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
