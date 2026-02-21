// /home/gary/repos/rustrules/crates/rustrules-core/src/parser/mod.rs
pub mod tokens;

use crate::error::{Result, RustrulesError};
use crate::expr::{Expression, RuleExpression, ConjunctionExpression, BooleanExpression};
use crate::operator::{Operator, Selector, Conjunction};
use crate::value::Value;
use tokens::{encode_string, decode_space, split_with_space, split_into_lines};

/// A parsed rule: a sequence of expressions to evaluate.
#[derive(Debug)]
pub struct ParsedRule {
    pub expressions: Vec<Box<dyn Expression>>,
}

/// Parse a DSL string into a list of expressions (simple space-based parsing).
pub fn parse_dsl(input: &str, data: &serde_json::Value) -> Result<Vec<Box<dyn Expression>>> {
    let mut expressions: Vec<Box<dyn Expression>> = Vec::new();
    let mut pending_text = String::new();
    let mut last_stmt: Option<RuleStatement> = None;

    let encoded = encode_string(input);
    let words = split_with_space(&encoded);

    for word in &words {
        let word = word.trim();
        if Conjunction::is_conjunction(word) {
            // Flush any pending rule text
            if !pending_text.is_empty() {
                let stmt = create_rule_stmt(&pending_text.trim(), &last_stmt);
                let expr = stmt.to_expression(data)?;
                expressions.push(expr);
                last_stmt = Some(stmt);
                pending_text.clear();
            }
            // Add conjunction expression
            let conj = Conjunction::from_str(word)?;
            expressions.push(Box::new(ConjunctionPlaceholder(conj)));
        } else {
            if !pending_text.is_empty() {
                pending_text.push(' ');
            }
            pending_text.push_str(word);
        }
    }

    // Flush remaining text
    if !pending_text.is_empty() {
        let stmt = create_rule_stmt(&pending_text.trim(), &last_stmt);
        let expr = stmt.to_expression(data)?;
        expressions.push(expr);
    }

    Ok(expressions)
}

/// Parse a DSL string with newline-based precedence parsing.
pub fn parse_dsl_with_precedence(input: &str, data: &serde_json::Value) -> Result<Vec<Box<dyn Expression>>> {
    let lines = split_into_lines(input);

    if lines.is_empty() {
        return Ok(vec![]);
    }

    // For single-line input, just use simple parsing
    if lines.len() == 1 {
        return parse_dsl(&lines[0], data);
    }

    // Multi-line: each line is either a conjunction keyword or a partial/full rule
    let mut all_exprs: Vec<Box<dyn Expression>> = Vec::new();

    for line in &lines {
        let trimmed = line.trim();
        if Conjunction::is_conjunction(trimmed) {
            let conj = Conjunction::from_str(trimmed)?;
            all_exprs.push(Box::new(ConjunctionPlaceholder(conj)));
        } else {
            // Check if line ends with a conjunction
            let encoded = encode_string(trimmed);
            let words = split_with_space(&encoded);

            if words.len() > 1 && Conjunction::is_conjunction(words.last().unwrap()) {
                // Line ends with AND/OR — parse the rule part, then add conjunction
                let conj_word = words.last().unwrap().clone();
                let rule_part: String = words[..words.len() - 1].join(" ");
                let mut line_exprs = parse_dsl(&rule_part, data)?;
                all_exprs.append(&mut line_exprs);

                let conj = Conjunction::from_str(&conj_word)?;
                all_exprs.push(Box::new(ConjunctionPlaceholder(conj)));
            } else {
                // Normal line
                let mut line_exprs = parse_dsl(trimmed, data)?;
                all_exprs.append(&mut line_exprs);
            }
        }
    }

    Ok(all_exprs)
}

/// Internal: a placeholder that marks where a conjunction sits in the expression list.
/// During evaluation, these get folded into actual conjunction logic.
#[derive(Debug)]
pub struct ConjunctionPlaceholder(pub Conjunction);

impl Expression for ConjunctionPlaceholder {
    fn evaluate(&self, _data: &serde_json::Value) -> Result<bool> {
        // This should never be called directly — it's consumed during rule evaluation
        match self.0 {
            Conjunction::And => Ok(true),
            Conjunction::Or => Ok(false),
        }
    }
}

impl ConjunctionPlaceholder {
    pub fn conjunction(&self) -> Conjunction {
        self.0
    }

    pub fn is_conjunction_placeholder(expr: &dyn Expression) -> bool {
        // Check via debug format since we can't downcast easily
        let debug_str = format!("{:?}", expr);
        debug_str.starts_with("ConjunctionPlaceholder")
    }
}

// ─── Statement Parsing ───

/// Intermediate representation of a parsed rule statement (before expression creation).
#[derive(Debug, Clone)]
pub struct RuleStatement {
    pub selector: String,
    pub source: Value,
    pub operator: String,
    pub target: Value,
}

impl RuleStatement {
    pub fn to_expression(&self, data: &serde_json::Value) -> Result<Box<dyn Expression>> {
        let selector = Selector::from_str(&self.selector).unwrap_or(Selector::This);
        let operator = Operator::from_str(&self.operator)?;

        Ok(Box::new(RuleExpression {
            selector,
            source: self.source.clone(),
            operator,
            target: self.target.clone(),
        }))
    }
}

/// Parse a rule statement from encoded text.
/// The Go version parses tokens in reverse order: target, operator, source, selector, branch.
fn create_rule_stmt(input: &str, existing: &Option<RuleStatement>) -> RuleStatement {
    let encoded = encode_string(input);
    let words = split_with_space(&encoded);
    let reversed: Vec<String> = words.into_iter().rev().collect();

    let get = |idx: usize| -> Option<String> {
        reversed.get(idx).map(|s| decode_space(s))
    };

    let target_str = get(0).unwrap_or_default();
    let operator_str = get(1).unwrap_or_default();
    let source_str = get(2);
    let selector_str = get(3);

    let target = Value::parse(&target_str);
    let operator = if !operator_str.is_empty() {
        operator_str.clone()
    } else if let Some(ref ex) = existing {
        ex.operator.clone()
    } else {
        String::new()
    };

    let source = if let Some(s) = source_str {
        Value::parse(&s)
    } else if let Some(ref ex) = existing {
        ex.source.clone()
    } else {
        Value::Path("data".to_string())
    };

    let selector = if let Some(s) = selector_str {
        if Selector::is_selector(&s) {
            s
        } else {
            existing
                .as_ref()
                .map(|e| e.selector.clone())
                .unwrap_or_else(|| "THIS".to_string())
        }
    } else {
        existing
            .as_ref()
            .map(|e| e.selector.clone())
            .unwrap_or_else(|| "THIS".to_string())
    };

    RuleStatement {
        selector,
        source,
        operator,
        target,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn test_data() -> serde_json::Value {
        json!({
            "country": "SOUTH A",
            "state": "FL",
            "orderItems": [
                {"weight": "11", "availableInventory": "D"},
                {"weight": "11", "availableInventory": "NC"}
            ]
        })
    }

    #[test]
    fn test_parse_simple_equals() {
        let data = test_data();
        let exprs = parse_dsl("country IsEqualTo 'SOUTH A'", &data).unwrap();
        assert_eq!(exprs.len(), 1);
        assert!(exprs[0].evaluate(&data).unwrap());
    }

    #[test]
    fn test_parse_value_to_value() {
        let data = test_data();
        let exprs = parse_dsl("'SOUTH A' IsEqualTo 'SOUTH A'", &data).unwrap();
        assert_eq!(exprs.len(), 1);
        assert!(exprs[0].evaluate(&data).unwrap());
    }

    #[test]
    fn test_parse_with_conjunction() {
        let data = test_data();
        let exprs = parse_dsl("country IsEqualTo 'SOUTH A' AND state IsEqualTo 'FL'", &data).unwrap();
        assert_eq!(exprs.len(), 3); // expr, AND, expr
    }

    #[test]
    fn test_parse_all_selector() {
        let data = test_data();
        let exprs = parse_dsl("ALL orderItems.weight IsEqualTo '11'", &data).unwrap();
        assert_eq!(exprs.len(), 1);
        assert!(exprs[0].evaluate(&data).unwrap());
    }

    #[test]
    fn test_parse_any_selector() {
        let data = test_data();
        let exprs = parse_dsl("ANY orderItems.availableInventory IsEqualTo 'NC'", &data).unwrap();
        assert_eq!(exprs.len(), 1);
        assert!(exprs[0].evaluate(&data).unwrap());
    }

    #[test]
    fn test_parse_precedence_multiline() {
        let data = json!({"country": "CANADA", "state": "FL"});
        let input = "country IsEqualTo 'CANADA'\nAND\nstate IsEqualTo 'FL'";
        let exprs = parse_dsl_with_precedence(input, &data).unwrap();
        assert!(exprs.len() >= 3);
    }
}
