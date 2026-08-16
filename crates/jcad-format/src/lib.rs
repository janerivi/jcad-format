mod model;
mod sketch_datums;
mod validation;

use std::error::Error as StdError;
use std::fmt;

pub use model::*;
pub use sketch_datums::*;
pub use validation::{validate, validate_with_options, ValidationIssue, ValidationOptions};

pub const JCAD_FORMAT: &str = "jcad";
pub const JCAD_VERSION: &str = "0.1";
pub const JCAD_PART_SCHEMA_ID: &str = "https://schema.prospercad.dev/jcad-part/v0.1.json";
pub const JCAD_SKETCH_SCHEMA_ID: &str = "https://schema.prospercad.dev/pcad-sketch/v0.json";

#[derive(Debug)]
pub enum Error {
    Json(serde_json::Error),
    Validation(Vec<ValidationIssue>),
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(error) => write!(formatter, "invalid JCAD JSON: {error}"),
            Self::Validation(issues) => {
                write!(
                    formatter,
                    "JCAD validation failed with {} issue(s)",
                    issues.len()
                )
            }
        }
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Self::Json(error) => Some(error),
            Self::Validation(_) => None,
        }
    }
}

impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

pub fn from_str(source: &str) -> Result<Document, Error> {
    let document: Document = serde_json::from_str(source)?;
    assert_valid(document)
}

pub fn from_slice(source: &[u8]) -> Result<Document, Error> {
    let document: Document = serde_json::from_slice(source)?;
    assert_valid(document)
}

pub fn to_string(document: &Document) -> Result<String, Error> {
    ensure_valid(document)?;
    let mut encoded = serde_json::to_string_pretty(document)?;
    encoded.push('\n');
    Ok(encoded)
}

pub fn to_vec(document: &Document) -> Result<Vec<u8>, Error> {
    Ok(to_string(document)?.into_bytes())
}

pub fn to_canonical_string(document: &Document) -> Result<String, Error> {
    ensure_valid(document)?;
    let mut value = serde_json::to_value(document)?;
    normalize_canonical_numbers(&mut value);
    Ok(serde_json::to_string(&value)?)
}

fn normalize_canonical_numbers(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Number(number) => {
            if let Some(number_value) = number.as_f64() {
                if number_value.fract() == 0.0
                    && number_value >= -9_007_199_254_740_991.0
                    && number_value <= 9_007_199_254_740_991.0
                {
                    *number = serde_json::Number::from(number_value as i64);
                }
            }
        }
        serde_json::Value::Array(values) => {
            for value in values {
                normalize_canonical_numbers(value);
            }
        }
        serde_json::Value::Object(values) => {
            for value in values.values_mut() {
                normalize_canonical_numbers(value);
            }
        }
        _ => {}
    }
}

fn assert_valid(document: Document) -> Result<Document, Error> {
    ensure_valid(&document)?;
    Ok(document)
}

fn ensure_valid(document: &Document) -> Result<(), Error> {
    let issues = validate(document);
    if issues.is_empty() {
        Ok(())
    } else {
        Err(Error::Validation(issues))
    }
}
