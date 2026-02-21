// /home/gary/repos/rustrules/crates/rustrules-core/src/value.rs
use crate::error::{Result, RustrulesError};
use crate::operator::{MathOperator, StringOperator};
use serde_json::Value as JsonValue;

/// A value in a rule expression. Can be a constant literal, a JSON path,
/// a math expression, or a string expression.
#[derive(Debug, Clone)]
pub enum Value {
    /// A literal string constant, e.g. 'USA'
    Constant(String),
    /// A JSON path to traverse, e.g. "user.address.zip"
    Path(String),
    /// A math expression like |ADD 5 10|
    MathExpr {
        operator: MathOperator,
        operand1: Box<Value>,
        operand2: Box<Value>,
    },
    /// A string expression like |TAKETILL '-' 'hello-world'|
    StringExpr {
        operator: StringOperator,
        operand1: Box<Value>,
        operand2: Box<Value>,
    },
}

impl Value {
    /// Parse a raw token into the appropriate Value type.
    ///
    /// - Tokens wrapped in single quotes → Constant
    /// - Tokens wrapped in pipes → MathExpr or StringExpr
    /// - Everything else → Path
    pub fn parse(input: &str) -> Self {
        let trimmed = input.trim();
        if trimmed.starts_with('\'') && trimmed.ends_with('\'') && trimmed.len() >= 2 {
            // Constant: strip quotes
            let inner = &trimmed[1..trimmed.len() - 1];
            Value::Constant(inner.to_string())
        } else if trimmed.starts_with('|') && trimmed.ends_with('|') && trimmed.len() >= 2 {
            // Pipe expression: math or string
            let inner = &trimmed[1..trimmed.len() - 1];
            Self::parse_pipe_expr(inner)
        } else {
            Value::Path(trimmed.to_string())
        }
    }

    /// Parse the inside of a pipe expression (already stripped of outer |...|).
    pub fn parse_pipe_expr(inner: &str) -> Self {
        let parts = split_respecting_quotes(inner.trim());
        if parts.is_empty() {
            return Value::Constant(String::new());
        }

        let op_name = &parts[0];

        if MathOperator::is_math_operator(op_name) {
            let math_op = MathOperator::from_str(op_name).unwrap();
            let operand1 = if parts.len() > 1 {
                Value::parse(&parts[1])
            } else {
                Value::Constant(String::new())
            };
            let operand2 = if parts.len() > 2 {
                Value::parse(&parts[2])
            } else {
                Value::Constant(String::new())
            };
            Value::MathExpr {
                operator: math_op,
                operand1: Box::new(operand1),
                operand2: Box::new(operand2),
            }
        } else {
            // Assume string operator
            let str_op = StringOperator::from_str(op_name)
                .unwrap_or(StringOperator::ToUpper); // fallback
            let operand1 = if parts.len() > 1 {
                Value::parse(&parts[1])
            } else {
                Value::Constant(String::new())
            };
            let operand2 = if parts.len() > 2 {
                Value::parse(&parts[2])
            } else {
                Value::Constant(String::new())
            };
            Value::StringExpr {
                operator: str_op,
                operand1: Box::new(operand1),
                operand2: Box::new(operand2),
            }
        }
    }

    /// Evaluate this value against a JSON context, producing a string result.
    pub fn evaluate(&self, data: &JsonValue) -> Result<String> {
        match self {
            Value::Constant(s) => Ok(s.clone()),
            Value::Path(path) => {
                let result = select_value(data, path);
                match result {
                    Some(JsonValue::String(s)) => Ok(s.clone()),
                    Some(JsonValue::Number(n)) => Ok(n.to_string()),
                    Some(JsonValue::Bool(b)) => Ok(b.to_string()),
                    Some(JsonValue::Null) => Ok(String::new()),
                    None => Ok(String::new()),
                    Some(other) => Ok(other.to_string()),
                }
            }
            Value::MathExpr {
                operator,
                operand1,
                operand2,
            } => {
                let v1_str = operand1.evaluate(data)?;
                let v2_str = operand2.evaluate(data)?;
                let a: i64 = v1_str.parse().unwrap_or(0);
                let b: i64 = v2_str.parse().unwrap_or(0);
                let result = operator.evaluate(a, b)?;
                Ok(result.to_string())
            }
            Value::StringExpr {
                operator,
                operand1,
                operand2,
            } => {
                let v1 = operand1.evaluate(data)?;
                let v2 = operand2.evaluate(data)?;
                operator.evaluate(&v1, &v2)
            }
        }
    }

    /// Return a display string for this value (for debugging/logging).
    pub fn display_str(&self) -> String {
        match self {
            Value::Constant(s) => format!("'{}'", s),
            Value::Path(p) => p.clone(),
            Value::MathExpr { operator, .. } => format!("|{}...|", operator),
            Value::StringExpr { operator, .. } => format!("|{}...|", operator),
        }
    }
}

/// Traverse a JSON value by dot-separated path.
pub fn select_value<'a>(data: &'a JsonValue, path: &str) -> Option<&'a JsonValue> {
    let parts: Vec<&str> = path.split('.').collect();
    let mut current = data;
    for part in parts {
        match current {
            JsonValue::Object(map) => {
                current = map.get(part)?;
            }
            _ => return None,
        }
    }
    Some(current)
}

/// Split a string by spaces, but keep quoted strings together.
fn split_respecting_quotes(input: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut quote_char = ' ';

    for ch in input.chars() {
        if !in_quotes && (ch == '\'' || ch == '|') {
            in_quotes = true;
            quote_char = ch;
            current.push(ch);
        } else if in_quotes && ch == quote_char {
            in_quotes = false;
            current.push(ch);
        } else if !in_quotes && ch == ' ' {
            if !current.is_empty() {
                parts.push(current.clone());
                current.clear();
            }
        } else {
            current.push(ch);
        }
    }
    if !current.is_empty() {
        parts.push(current);
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_constant_value() {
        let v = Value::parse("'USA'");
        let result = v.evaluate(&json!({})).unwrap();
        assert_eq!(result, "USA");
    }

    #[test]
    fn test_path_value_string() {
        let v = Value::parse("country");
        let data = json!({"country": "USA"});
        let result = v.evaluate(&data).unwrap();
        assert_eq!(result, "USA");
    }

    #[test]
    fn test_path_value_number() {
        let v = Value::parse("id");
        let data = json!({"id": 25});
        let result = v.evaluate(&data).unwrap();
        assert_eq!(result, "25");
    }

    #[test]
    fn test_path_value_nested() {
        let v = Value::parse("testobj.id");
        let data = json!({"testobj": {"id": "3"}});
        let result = v.evaluate(&data).unwrap();
        assert_eq!(result, "3");
    }

    #[test]
    fn test_path_value_missing() {
        let v = Value::parse("missing");
        let data = json!({"country": "USA"});
        let result = v.evaluate(&data).unwrap();
        assert_eq!(result, "");
    }

    #[test]
    fn test_math_expression_add() {
        let v = Value::parse_pipe_expr("ADD '5' '10'");
        let result = v.evaluate(&json!({})).unwrap();
        assert_eq!(result, "15");
    }

    #[test]
    fn test_math_expression_mul() {
        let v = Value::parse_pipe_expr("MUL '6' '6'");
        let result = v.evaluate(&json!({})).unwrap();
        assert_eq!(result, "36");
    }

    #[test]
    fn test_math_expression_div() {
        let v = Value::parse_pipe_expr("DIV '120' '6'");
        let result = v.evaluate(&json!({})).unwrap();
        assert_eq!(result, "20");
    }

    #[test]
    fn test_math_expression_square() {
        let v = Value::parse_pipe_expr("SQUARE '16'");
        let result = v.evaluate(&json!({})).unwrap();
        assert_eq!(result, "256");
    }

    #[test]
    fn test_string_expression_toupper() {
        let v = Value::parse("|TOUPPER 'test'|");
        let result = v.evaluate(&json!({})).unwrap();
        assert_eq!(result, "TEST");
    }

    #[test]
    fn test_string_expression_tolower() {
        let v = Value::parse("|TOLOWER 'TEST'|");
        let result = v.evaluate(&json!({})).unwrap();
        assert_eq!(result, "test");
    }

    #[test]
    fn test_string_expression_taketill() {
        let v = Value::parse_pipe_expr("TAKETILL '-' 'SOUTH-EAST'");
        let result = v.evaluate(&json!({})).unwrap();
        assert_eq!(result, "SOUTH");
    }

    #[test]
    fn test_select_value_simple() {
        let data = json!({"country": "USA"});
        assert_eq!(select_value(&data, "country"), Some(&json!("USA")));
    }

    #[test]
    fn test_select_value_nested() {
        let data = json!({"a": {"b": {"c": 42}}});
        assert_eq!(select_value(&data, "a.b.c"), Some(&json!(42)));
    }

    #[test]
    fn test_select_value_missing() {
        let data = json!({"a": 1});
        assert_eq!(select_value(&data, "b"), None);
    }

    #[test]
    fn test_split_respecting_quotes() {
        let result = split_respecting_quotes("country IsEqualTo 'SOUTH A'");
        assert_eq!(result, vec!["country", "IsEqualTo", "'SOUTH A'"]);
    }
}
