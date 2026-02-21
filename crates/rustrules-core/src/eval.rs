// /home/gary/repos/rustrules/crates/rustrules-core/src/eval.rs
use crate::error::{Result, RustrulesError};
use crate::expr::{Expression, BooleanExpression, ConjunctionExpression};
use crate::operator::Conjunction;
use crate::parser::{self, ConjunctionPlaceholder};
use serde_json::Value as JsonValue;
use std::any::Any;

/// Evaluate a DSL rule string against JSON data using simple space-based parsing.
pub fn dsl_evaluate(rule: &str, data: &JsonValue) -> Result<bool> {
    let expressions = parser::parse_dsl(rule, data)?;
    evaluate_expression_list(&expressions, data)
}

/// Evaluate a DSL rule string against JSON data using precedence-based (multi-line) parsing.
pub fn evaluate_rules(rule: &str, data: &JsonValue) -> Result<bool> {
    let expressions = parser::parse_dsl_with_precedence(rule, data)?;
    evaluate_expression_list(&expressions, data)
}

/// Fold a list of expressions (with conjunction placeholders interspersed) into a single bool.
///
/// The expression list follows the pattern:
///   [expr, ConjunctionPlaceholder, expr, ConjunctionPlaceholder, expr, ...]
///
/// We reduce left-to-right: when we see a conjunction placeholder, we combine
/// the accumulated result with the next expression.
fn evaluate_expression_list(expressions: &[Box<dyn Expression>], data: &JsonValue) -> Result<bool> {
    if expressions.is_empty() {
        return Ok(false);
    }

    let mut iter = expressions.iter();
    let first = iter.next().unwrap();

    // If the first expression is a conjunction placeholder (bare "AND" or "OR"),
    // use its identity value as the seed.
    let mut accumulator = if ConjunctionPlaceholder::is_conjunction_placeholder(first.as_ref()) {
        let debug = format!("{:?}", first);
        if debug.contains("And") {
            true
        } else {
            false
        }
    } else {
        first.evaluate(data)?
    };

    let mut pending_conjunction: Option<Conjunction> = None;

    for expr in iter {
        if ConjunctionPlaceholder::is_conjunction_placeholder(expr.as_ref()) {
            let debug = format!("{:?}", expr);
            pending_conjunction = if debug.contains("And") {
                Some(Conjunction::And)
            } else {
                Some(Conjunction::Or)
            };
        } else {
            let val = expr.evaluate(data)?;
            if let Some(conj) = pending_conjunction.take() {
                accumulator = match conj {
                    Conjunction::And => accumulator && val,
                    Conjunction::Or => accumulator || val,
                };
            } else {
                // No conjunction between expressions — default to OR
                accumulator = accumulator || val;
            }
        }
    }

    Ok(accumulator)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn test_data() -> JsonValue {
        json!({
            "id": 25,
            "state": "FL",
            "country": "SOUTH A",
            "orderItems": [
                {"weight": "11", "availableInventory": "D"},
                {"weight": "11", "availableInventory": "NC"}
            ]
        })
    }

    #[test]
    fn test_value_equals_value() {
        let data = test_data();
        assert!(dsl_evaluate("'SOUTH A' IsEqualTo 'SOUTH A'", &data).unwrap());
    }

    #[test]
    fn test_value_equals_path() {
        let data = test_data();
        assert!(dsl_evaluate("'SOUTH A' IsEqualTo country", &data).unwrap());
    }

    #[test]
    fn test_path_equals_value() {
        let data = test_data();
        assert!(dsl_evaluate("country IsEqualTo 'SOUTH A'", &data).unwrap());
    }

    #[test]
    fn test_path_equals_path() {
        let data = test_data();
        assert!(dsl_evaluate("country IsEqualTo country AND country IsEqualTo country", &data).unwrap());
    }

    #[test]
    fn test_all_selector_pass() {
        let data = test_data();
        assert!(dsl_evaluate("ALL orderItems.weight IsEqualTo '11'", &data).unwrap());
    }

    #[test]
    fn test_all_selector_fail() {
        let data = test_data();
        assert!(!dsl_evaluate("ALL orderItems.weight IsEqualTo '0'", &data).unwrap());
    }

    #[test]
    fn test_any_selector_pass() {
        let data = test_data();
        assert!(dsl_evaluate("ANY orderItems.availableInventory IsEqualTo 'NC'", &data).unwrap());
    }

    #[test]
    fn test_any_selector_fail() {
        let data = test_data();
        assert!(!dsl_evaluate("ANY orderItems.weight IsEqualTo 'NV'", &data).unwrap());
    }

    #[test]
    fn test_single_conjunction() {
        let data = test_data();
        assert!(!dsl_evaluate("OR", &data).unwrap());
    }

    #[test]
    fn test_with_precedence() {
        let data = test_data();
        let rule = "country IsEqualTo 'CANADA'\nAND\ncountry IsEqualTo 'CANADA' AND\ncountry IsEqualTo 'CANADA' AND\nstate IsEqualTo 'L'";
        assert!(!evaluate_rules(rule, &data).unwrap());
    }

    #[test]
    fn test_taketill_expression() {
        let data = test_data();
        assert!(evaluate_rules("'SOUTH' IsEqualTo |TAKETILL '-' 'SOUTH-'|", &data).unwrap());
    }

    #[test]
    fn test_math_expression_in_rule() {
        let data = test_data();
        assert!(dsl_evaluate("'10' IsEqualTo |ADD '5' '5'|", &data).unwrap());
    }
}
