// /home/gary/repos/rustrules/tests/evaluator_tests.rs
use rustrules_core::{dsl_evaluate, evaluate_rules};
use serde_json::json;

fn test_data() -> serde_json::Value {
    json!({
        "id": 25,
        "zip5": 33076,
        "zip3": "333",
        "state": "FL",
        "country": "SOUTH A",
        "subtotal": "25.00",
        "promoamount": 1.00,
        "testobj": {
            "id": "3",
            "productId": 34354,
            "quantity": 3,
            "warehouse": "",
            "name": "test product 1",
            "availableInventory": "",
            "promos": []
        },
        "orderItems": [
            {
                "id": 3,
                "productId": 34354,
                "quantity": 3,
                "warehouse": "",
                "weight": "11",
                "name": "test product 1",
                "availableInventory": "D",
                "promos": []
            },
            {
                "id": 3,
                "productId": 34354,
                "quantity": 3,
                "weight": "11",
                "warehouse": "",
                "name": "test product 1",
                "availableInventory": "NC",
                "promos": []
            }
        ],
        "promos": []
    })
}

#[test]
fn test_compare_value_and_value() {
    assert!(dsl_evaluate("'SOUTH A' IsEqualTo 'SOUTH A'", &test_data()).unwrap());
}

#[test]
fn test_compare_value_and_path() {
    assert!(dsl_evaluate("'SOUTH A' IsEqualTo country", &test_data()).unwrap());
}

#[test]
fn test_compare_path_and_value() {
    assert!(dsl_evaluate("country IsEqualTo 'SOUTH A'", &test_data()).unwrap());
}

#[test]
fn test_compare_path_and_path() {
    assert!(dsl_evaluate(
        "country IsEqualTo country AND country IsEqualTo country",
        &test_data()
    ).unwrap());
}

#[test]
fn test_all_selector_pass() {
    assert!(dsl_evaluate("ALL orderItems.weight IsEqualTo '11'", &test_data()).unwrap());
}

#[test]
fn test_all_selector_fail() {
    assert!(!dsl_evaluate("ALL orderItems.weight IsEqualTo '0'", &test_data()).unwrap());
}

#[test]
fn test_any_selector_pass() {
    assert!(dsl_evaluate(
        "ANY orderItems.availableInventory IsEqualTo 'NC'",
        &test_data()
    ).unwrap());
}

#[test]
fn test_any_selector_fail() {
    assert!(!dsl_evaluate("ANY orderItems.weight IsEqualTo 'NV'", &test_data()).unwrap());
}

#[test]
fn test_single_conjunction_or() {
    assert!(!dsl_evaluate("OR", &test_data()).unwrap());
}

#[test]
fn test_with_precedence() {
    let rule = "country IsEqualTo 'CANADA'\nAND\ncountry IsEqualTo 'CANADA' AND\ncountry IsEqualTo 'CANADA' AND\nstate IsEqualTo 'L'";
    assert!(!evaluate_rules(rule, &test_data()).unwrap());
}

#[test]
fn test_taketill_in_rule() {
    assert!(evaluate_rules(
        "'SOUTH' IsEqualTo |TAKETILL '-' 'SOUTH-'|",
        &test_data()
    ).unwrap());
}

#[test]
fn test_math_add_in_rule() {
    assert!(dsl_evaluate("'10' IsEqualTo |ADD '5' '5'|", &test_data()).unwrap());
}

// ─── New operator tests (not in Go original) ───

#[test]
fn test_not_equal_to() {
    assert!(dsl_evaluate("country IsNotEqualTo 'USA'", &test_data()).unwrap());
}

#[test]
fn test_greater_than() {
    assert!(dsl_evaluate("'30' IsGreaterThan '25'", &test_data()).unwrap());
}

#[test]
fn test_greater_than_or_equal() {
    assert!(dsl_evaluate("'25' IsGreaterThanOrEqualTo '25'", &test_data()).unwrap());
}

#[test]
fn test_less_than() {
    assert!(dsl_evaluate("'20' IsLessThan '25'", &test_data()).unwrap());
}

#[test]
fn test_less_than_or_equal() {
    assert!(dsl_evaluate("'25' IsLessThanOrEqualTo '25'", &test_data()).unwrap());
}

#[test]
fn test_contains_operator() {
    assert!(dsl_evaluate("'SOUTH A' Contains 'SOUTH'", &test_data()).unwrap());
}

#[test]
fn test_starts_with_operator() {
    assert!(dsl_evaluate("'SOUTH A' StartsWith 'SOUTH'", &test_data()).unwrap());
}

#[test]
fn test_ends_with_operator() {
    assert!(dsl_evaluate("'SOUTH A' EndsWith 'A'", &test_data()).unwrap());
}

#[test]
fn test_is_null_operator() {
    let data = json!({"name": ""});
    assert!(dsl_evaluate("name IsNull ''", &data).unwrap());
}

#[test]
fn test_is_not_null_operator() {
    assert!(dsl_evaluate("country IsNotNull ''", &test_data()).unwrap());
}

#[test]
fn test_is_like_regex() {
    assert!(dsl_evaluate("'SOUTH A' IsLike '^SOUTH.*'", &test_data()).unwrap());
}

#[test]
fn test_is_not_like_regex() {
    assert!(dsl_evaluate("'SOUTH A' IsNotLike '^NORTH.*'", &test_data()).unwrap());
}
