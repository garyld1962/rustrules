// /home/gary/repos/rustrules/crates/rustrules-core/src/expr/mod.rs
pub mod rule_expr;
pub mod conjunction_expr;
pub mod boolean_expr;

use crate::error::Result;
use serde_json::Value as JsonValue;
use std::fmt::Debug;

/// The core trait for all evaluable expressions.
pub trait Expression: Debug + Send + Sync {
    fn evaluate(&self, data: &JsonValue) -> Result<bool>;
}

pub use rule_expr::RuleExpression;
pub use conjunction_expr::ConjunctionExpression;
pub use boolean_expr::BooleanExpression;
