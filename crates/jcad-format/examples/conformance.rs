use std::env;
use std::fs;

use jcad_format::{
    to_canonical_string, validate, validate_with_options, Document, ValidationIssue,
    ValidationOptions,
};
use serde_json::{json, Value};

fn main() {
    let records = env::args().skip(1).map(record).collect::<Vec<_>>();
    println!(
        "{}",
        serde_json::to_string(&records).expect("serialize conformance output")
    );
}

fn record(path: String) -> Value {
    let source = match fs::read_to_string(&path) {
        Ok(source) => source,
        Err(error) => return json!({ "path": path, "decodeError": error.to_string() }),
    };
    let document: Document = match serde_json::from_str(&source) {
        Ok(document) => document,
        Err(error) => return json!({ "path": path, "decodeError": error.to_string() }),
    };
    let issues = validate(&document);
    let repairable_issues = validate_with_options(
        &document,
        ValidationOptions {
            repairable_topology: true,
        },
    );
    json!({
        "path": path,
        "issues": summarize(&issues),
        "repairableIssues": summarize(&repairable_issues),
        "canonical": if issues.is_empty() {
            Some(to_canonical_string(&document).expect("canonical encoding"))
        } else {
            None
        },
    })
}

fn summarize(issues: &[ValidationIssue]) -> Vec<Value> {
    issues
        .iter()
        .map(|issue| json!({ "code": issue.code, "path": issue.path }))
        .collect()
}
