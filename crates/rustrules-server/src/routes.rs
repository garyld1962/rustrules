// /home/gary/repos/rustrules/crates/rustrules-server/src/routes.rs
use axum::{
    extract::Json,
    http::StatusCode,
    response::IntoResponse,
};
use rustrules_core::{self, MathOperator, StringOperator, Operator, Value, RuleInput as CoreRuleInput, rule_source_from_input, process_rules};
use crate::models::*;
use std::collections::HashMap;

pub async fn status() -> impl IntoResponse {
    Json(StatusResponse {
        status: "Service running".to_string(),
    })
}

pub async fn math_operators() -> impl IntoResponse {
    Json(OperatorListResponse {
        operators: MathOperator::list().into_iter().map(String::from).collect(),
    })
}

pub async fn string_operators() -> impl IntoResponse {
    Json(OperatorListResponse {
        operators: StringOperator::list().into_iter().map(String::from).collect(),
    })
}

pub async fn comparison_operators() -> impl IntoResponse {
    Json(OperatorListResponse {
        operators: Operator::list().into_iter().map(String::from).collect(),
    })
}

pub async fn evaluate_rule(
    Json(payload): Json<RuleRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    let core_input = match payload.rule {
        RuleInput::Single(s) => CoreRuleInput::Single(s),
        RuleInput::Collection(v) => CoreRuleInput::Collection(v),
        RuleInput::Named(m) => CoreRuleInput::Named(m),
    };

    let source = rule_source_from_input(core_input);
    match process_rules(&source, &payload.data) {
        Ok(result) => {
            let json_result = match result {
                rustrules_core::RuleResult::Single(b) => serde_json::json!({"result": b}),
                rustrules_core::RuleResult::List(v) => serde_json::json!({"result": v}),
                rustrules_core::RuleResult::Named(m) => serde_json::json!({"result": m}),
            };
            Ok(Json(json_result))
        }
        Err(e) => Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(ErrorResponse {
                error: e.to_string(),
            }),
        )),
    }
}

pub async fn evaluate_expression(
    Json(payload): Json<ExpressionRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    let value = Value::parse(&payload.expression);
    match value.evaluate(&payload.data) {
        Ok(result) => Ok(Json(SuccessResponse { result })),
        Err(e) => Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(ErrorResponse {
                error: e.to_string(),
            }),
        )),
    }
}
