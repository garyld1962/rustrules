// /home/gary/repos/rustrules/crates/rustrules-core/src/expr/conjunction_expr.rs
use super::Expression;
use crate::error::Result;
use crate::operator::Conjunction;
use serde_json::Value as JsonValue;

/// Combines two or more expressions with AND/OR logic.
#[derive(Debug)]
pub struct ConjunctionExpression {
    pub conjunction: Conjunction,
    pub expressions: Vec<Box<dyn Expression>>,
}

impl ConjunctionExpression {
    pub fn new(conjunction: Conjunction) -> Self {
        Self {
            conjunction,
            expressions: Vec::new(),
        }
    }

    pub fn with(mut self, expr: Box<dyn Expression>) -> Self {
        self.expressions.push(expr);
        self
    }
}

impl Expression for ConjunctionExpression {
    fn evaluate(&self, data: &JsonValue) -> Result<bool> {
        if self.expressions.is_empty() {
            return match self.conjunction {
                Conjunction::And => Ok(true),
                Conjunction::Or => Ok(false),
            };
        }

        match self.conjunction {
            Conjunction::And => {
                for expr in &self.expressions {
                    if !expr.evaluate(data)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            Conjunction::Or => {
                for expr in &self.expressions {
                    if expr.evaluate(data)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::expr::BooleanExpression;
    use serde_json::json;

    #[test]
    fn test_and_both_true() {
        let expr = ConjunctionExpression::new(Conjunction::And)
            .with(Box::new(BooleanExpression(true)))
            .with(Box::new(BooleanExpression(true)));
        assert!(expr.evaluate(&json!({})).unwrap());
    }

    #[test]
    fn test_and_one_false() {
        let expr = ConjunctionExpression::new(Conjunction::And)
            .with(Box::new(BooleanExpression(true)))
            .with(Box::new(BooleanExpression(false)));
        assert!(!expr.evaluate(&json!({})).unwrap());
    }

    #[test]
    fn test_or_one_true() {
        let expr = ConjunctionExpression::new(Conjunction::Or)
            .with(Box::new(BooleanExpression(false)))
            .with(Box::new(BooleanExpression(true)));
        assert!(expr.evaluate(&json!({})).unwrap());
    }

    #[test]
    fn test_or_both_false() {
        let expr = ConjunctionExpression::new(Conjunction::Or)
            .with(Box::new(BooleanExpression(false)))
            .with(Box::new(BooleanExpression(false)));
        assert!(!expr.evaluate(&json!({})).unwrap());
    }

    #[test]
    fn test_empty_and() {
        let expr = ConjunctionExpression::new(Conjunction::And);
        assert!(expr.evaluate(&json!({})).unwrap()); // vacuous truth
    }

    #[test]
    fn test_empty_or() {
        let expr = ConjunctionExpression::new(Conjunction::Or);
        assert!(!expr.evaluate(&json!({})).unwrap());
    }
}
