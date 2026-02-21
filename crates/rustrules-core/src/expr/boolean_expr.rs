// /home/gary/repos/rustrules/crates/rustrules-core/src/expr/boolean_expr.rs
use super::Expression;
use crate::error::Result;
use serde_json::Value as JsonValue;

/// A constant boolean expression.
#[derive(Debug, Clone)]
pub struct BooleanExpression(pub bool);

impl Expression for BooleanExpression {
    fn evaluate(&self, _data: &JsonValue) -> Result<bool> {
        Ok(self.0)
    }
}
