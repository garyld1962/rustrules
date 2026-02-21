pub mod error;
pub mod operator;
pub mod value;
pub mod expr;
pub mod parser;
pub mod eval;
pub mod rule;

// Re-export primary API
pub use error::{RustrulesError, Result};
pub use eval::{dsl_evaluate, evaluate_rules};
pub use operator::{Operator, Selector, Conjunction, MathOperator, StringOperator};
pub use value::Value;
pub use expr::{Expression, RuleExpression, ConjunctionExpression, BooleanExpression};
pub use rule::{process_rules, RuleSource, RuleResult, RuleInput, rule_source_from_input};
