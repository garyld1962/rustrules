// /home/gary/repos/rustrules/crates/rustrules-core/src/expr/rule_expr.rs
use super::Expression;
use crate::error::Result;
use crate::operator::{Operator, Selector, Conjunction};
use crate::value::Value;
use serde_json::Value as JsonValue;

/// An expression that compares a source value against a target using an operator.
#[derive(Debug, Clone)]
pub struct RuleExpression {
    pub selector: Selector,
    pub source: Value,
    pub operator: Operator,
    pub target: Value,
}

impl Expression for RuleExpression {
    fn evaluate(&self, data: &JsonValue) -> Result<bool> {
        match self.selector {
            Selector::This => self.evaluate_this(data),
            Selector::Any => self.evaluate_collection(data, Conjunction::Or),
            Selector::All => self.evaluate_collection(data, Conjunction::And),
        }
    }
}

impl RuleExpression {
    fn evaluate_this(&self, data: &JsonValue) -> Result<bool> {
        let source_val = self.source.evaluate(data)?;
        let target_val = self.target.evaluate(data)?;
        self.operator.evaluate(&source_val, &target_val)
    }

    fn evaluate_collection(&self, data: &JsonValue, conjunction: Conjunction) -> Result<bool> {
        // The source path is something like "orderItems.weight"
        // We need to split into array path ("orderItems") and key ("weight")
        let source_path = match &self.source {
            Value::Path(p) => p.clone(),
            _ => return self.evaluate_this(data),
        };

        let (array_path, key) = match source_path.rsplit_once('.') {
            Some((arr, k)) => (arr, k),
            None => return self.evaluate_this(data),
        };

        // Get the array from data
        let array = crate::value::select_value(data, array_path);
        let array = match array {
            Some(JsonValue::Array(arr)) => arr,
            _ => return Ok(false),
        };

        if array.is_empty() {
            return match conjunction {
                Conjunction::And => Ok(true),  // vacuous truth
                Conjunction::Or => Ok(false),
            };
        }

        let mut results = Vec::new();
        for item in array {
            // Get the value at `key` within this array element
            let item_val = crate::value::select_value(item, key);
            let value_str = match item_val {
                Some(JsonValue::String(s)) => s.clone(),
                Some(JsonValue::Number(n)) => n.to_string(),
                Some(JsonValue::Bool(b)) => b.to_string(),
                Some(JsonValue::Null) | None => String::new(),
                Some(other) => other.to_string(),
            };

            let target_val = self.target.evaluate(item)?;
            let result = self.operator.evaluate(&value_str, &target_val)?;
            results.push(result);
        }

        match conjunction {
            Conjunction::And => Ok(results.iter().all(|&r| r)),
            Conjunction::Or => Ok(results.iter().any(|&r| r)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_rule_expr_simple_equals() {
        let expr = RuleExpression {
            selector: Selector::This,
            source: Value::Constant("USA".to_string()),
            operator: Operator::IsEqualTo,
            target: Value::Constant("USA".to_string()),
        };
        assert!(expr.evaluate(&json!({})).unwrap());
    }

    #[test]
    fn test_rule_expr_path_equals() {
        let expr = RuleExpression {
            selector: Selector::This,
            source: Value::Path("country".to_string()),
            operator: Operator::IsEqualTo,
            target: Value::Constant("USA".to_string()),
        };
        assert!(expr.evaluate(&json!({"country": "USA"})).unwrap());
    }

    #[test]
    fn test_rule_expr_all_selector() {
        let expr = RuleExpression {
            selector: Selector::All,
            source: Value::Path("items.weight".to_string()),
            operator: Operator::IsEqualTo,
            target: Value::Constant("11".to_string()),
        };
        let data = json!({
            "items": [
                {"weight": "11"},
                {"weight": "11"},
            ]
        });
        assert!(expr.evaluate(&data).unwrap());
    }

    #[test]
    fn test_rule_expr_all_selector_fail() {
        let expr = RuleExpression {
            selector: Selector::All,
            source: Value::Path("items.weight".to_string()),
            operator: Operator::IsEqualTo,
            target: Value::Constant("11".to_string()),
        };
        let data = json!({
            "items": [
                {"weight": "11"},
                {"weight": "5"},
            ]
        });
        assert!(!expr.evaluate(&data).unwrap());
    }

    #[test]
    fn test_rule_expr_any_selector() {
        let expr = RuleExpression {
            selector: Selector::Any,
            source: Value::Path("items.name".to_string()),
            operator: Operator::IsEqualTo,
            target: Value::Constant("NC".to_string()),
        };
        let data = json!({
            "items": [
                {"name": "D"},
                {"name": "NC"},
            ]
        });
        assert!(expr.evaluate(&data).unwrap());
    }

    #[test]
    fn test_rule_expr_any_selector_fail() {
        let expr = RuleExpression {
            selector: Selector::Any,
            source: Value::Path("items.name".to_string()),
            operator: Operator::IsEqualTo,
            target: Value::Constant("NV".to_string()),
        };
        let data = json!({
            "items": [
                {"name": "D"},
                {"name": "NC"},
            ]
        });
        assert!(!expr.evaluate(&data).unwrap());
    }
}
