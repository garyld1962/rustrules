// /home/gary/repos/rustrules/crates/rustrules-server/src/models.rs
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Request body for the /rule endpoint.
#[derive(Debug, Deserialize)]
pub struct RuleRequest {
    pub rule: RuleInput,
    pub data: serde_json::Value,
}

/// Polymorphic rule input: a single string, a list, or a named map.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum RuleInput {
    Named(HashMap<String, String>),
    Collection(Vec<String>),
    Single(String),
}

/// Request body for the /expression endpoint.
#[derive(Debug, Deserialize)]
pub struct ExpressionRequest {
    pub expression: String,
    #[serde(default)]
    pub data: serde_json::Value,
}

/// Successful response wrapper.
#[derive(Debug, Serialize)]
pub struct SuccessResponse<T: Serialize> {
    pub result: T,
}

/// Error response.
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

/// Operator list response.
#[derive(Debug, Serialize)]
pub struct OperatorListResponse {
    pub operators: Vec<String>,
}

/// Health check response.
#[derive(Debug, Serialize)]
pub struct StatusResponse {
    pub status: String,
}
