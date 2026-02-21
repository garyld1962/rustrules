// /home/gary/repos/rustrules/crates/rustrules-core/src/operator.rs
use crate::error::{Result, RustrulesError};
use std::fmt;

// ─── Comparison Operators ───

/// Comparison operators for rule expressions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Operator {
    IsEqualTo,
    IsNotEqualTo,
    IsGreaterThan,
    IsGreaterThanOrEqualTo,
    IsLessThan,
    IsLessThanOrEqualTo,
    Contains,
    StartsWith,
    EndsWith,
    IsNull,
    IsNotNull,
    In,
    NotIn,
    IsLike,
    IsNotLike,
    IsTrue,
    IsFalse,
}

impl Operator {
    pub fn from_str(s: &str) -> Result<Self> {
        match s {
            "IsEqualTo" => Ok(Self::IsEqualTo),
            "IsNotEqualTo" => Ok(Self::IsNotEqualTo),
            "IsGreaterThan" => Ok(Self::IsGreaterThan),
            "IsGreaterThanOrEqualTo" => Ok(Self::IsGreaterThanOrEqualTo),
            "IsLessThan" => Ok(Self::IsLessThan),
            "IsLessThanOrEqualTo" => Ok(Self::IsLessThanOrEqualTo),
            "Contains" => Ok(Self::Contains),
            "StartsWith" => Ok(Self::StartsWith),
            "EndsWith" => Ok(Self::EndsWith),
            "IsNull" => Ok(Self::IsNull),
            "IsNotNull" => Ok(Self::IsNotNull),
            "In" => Ok(Self::In),
            "NotIn" => Ok(Self::NotIn),
            "IsLike" => Ok(Self::IsLike),
            "IsNotLike" => Ok(Self::IsNotLike),
            "IsTrue" => Ok(Self::IsTrue),
            "IsFalse" => Ok(Self::IsFalse),
            other => Err(RustrulesError::UnknownOperator(other.to_string())),
        }
    }

    /// Evaluate this operator against two string operands.
    pub fn evaluate(&self, value: &str, target: &str) -> Result<bool> {
        match self {
            Self::IsEqualTo => Ok(value == target),
            Self::IsNotEqualTo => Ok(value != target),
            Self::IsGreaterThan => compare_numbers(value, target, |a, b| a > b),
            Self::IsGreaterThanOrEqualTo => compare_numbers(value, target, |a, b| a >= b),
            Self::IsLessThan => compare_numbers(value, target, |a, b| a < b),
            Self::IsLessThanOrEqualTo => compare_numbers(value, target, |a, b| a <= b),
            Self::Contains => Ok(value.contains(target)),
            Self::StartsWith => Ok(value.starts_with(target)),
            Self::EndsWith => Ok(value.ends_with(target)),
            Self::IsNull => Ok(value.is_empty()),
            Self::IsNotNull => Ok(!value.is_empty()),
            Self::In => {
                // target is comma-separated list
                Ok(target.split(',').any(|item| item.trim() == value))
            }
            Self::NotIn => {
                Ok(!target.split(',').any(|item| item.trim() == value))
            }
            Self::IsLike => {
                let re = regex::Regex::new(target)
                    .map_err(|e| RustrulesError::InvalidRegex(e.to_string()))?;
                Ok(re.is_match(value))
            }
            Self::IsNotLike => {
                let re = regex::Regex::new(target)
                    .map_err(|e| RustrulesError::InvalidRegex(e.to_string()))?;
                Ok(!re.is_match(value))
            }
            Self::IsTrue => {
                let b = target.parse::<bool>().map_err(|_| {
                    RustrulesError::TypeMismatch {
                        expected: "bool".into(),
                        got: target.into(),
                    }
                })?;
                Ok(b)
            }
            Self::IsFalse => {
                let b = target.parse::<bool>().map_err(|_| {
                    RustrulesError::TypeMismatch {
                        expected: "bool".into(),
                        got: target.into(),
                    }
                })?;
                Ok(!b)
            }
        }
    }

    pub fn is_operator(s: &str) -> bool {
        Self::from_str(s).is_ok()
    }

    /// List all operator names.
    pub fn list() -> Vec<&'static str> {
        vec![
            "IsEqualTo", "IsNotEqualTo", "IsGreaterThan", "IsGreaterThanOrEqualTo",
            "IsLessThan", "IsLessThanOrEqualTo", "Contains", "StartsWith", "EndsWith",
            "IsNull", "IsNotNull", "In", "NotIn", "IsLike", "IsNotLike", "IsTrue", "IsFalse",
        ]
    }
}

impl fmt::Display for Operator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::IsEqualTo => "IsEqualTo",
            Self::IsNotEqualTo => "IsNotEqualTo",
            Self::IsGreaterThan => "IsGreaterThan",
            Self::IsGreaterThanOrEqualTo => "IsGreaterThanOrEqualTo",
            Self::IsLessThan => "IsLessThan",
            Self::IsLessThanOrEqualTo => "IsLessThanOrEqualTo",
            Self::Contains => "Contains",
            Self::StartsWith => "StartsWith",
            Self::EndsWith => "EndsWith",
            Self::IsNull => "IsNull",
            Self::IsNotNull => "IsNotNull",
            Self::In => "In",
            Self::NotIn => "NotIn",
            Self::IsLike => "IsLike",
            Self::IsNotLike => "IsNotLike",
            Self::IsTrue => "IsTrue",
            Self::IsFalse => "IsFalse",
        };
        write!(f, "{}", name)
    }
}

fn compare_numbers(v: &str, t: &str, cmp: fn(f64, f64) -> bool) -> Result<bool> {
    let val1: f64 = v.parse().map_err(|_| RustrulesError::TypeMismatch {
        expected: "number".into(),
        got: v.into(),
    })?;
    let val2: f64 = t.parse().map_err(|_| RustrulesError::TypeMismatch {
        expected: "number".into(),
        got: t.into(),
    })?;
    Ok(cmp(val1, val2))
}

// ─── Selector ───

/// Selectors determine how a JSON path is treated (single value vs array).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Selector {
    This,
    Any,
    All,
}

impl Selector {
    pub fn from_str(s: &str) -> Result<Self> {
        match s {
            "THIS" => Ok(Self::This),
            "ANY" => Ok(Self::Any),
            "ALL" => Ok(Self::All),
            other => Err(RustrulesError::UnknownSelector(other.to_string())),
        }
    }

    pub fn is_selector(s: &str) -> bool {
        Self::from_str(s).is_ok()
    }
}

impl fmt::Display for Selector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::This => write!(f, "THIS"),
            Self::Any => write!(f, "ANY"),
            Self::All => write!(f, "ALL"),
        }
    }
}

// ─── Conjunction ───

/// Logical connectors between expressions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Conjunction {
    And,
    Or,
}

impl Conjunction {
    pub fn from_str(s: &str) -> Result<Self> {
        match s {
            "AND" => Ok(Self::And),
            "OR" => Ok(Self::Or),
            other => Err(RustrulesError::UnknownConjunction(other.to_string())),
        }
    }

    pub fn is_conjunction(s: &str) -> bool {
        Self::from_str(s).is_ok()
    }
}

impl fmt::Display for Conjunction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::And => write!(f, "AND"),
            Self::Or => write!(f, "OR"),
        }
    }
}

// ─── Math Operators ───

/// Arithmetic operators for math expressions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MathOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Square,
}

impl MathOperator {
    pub fn from_str(s: &str) -> Result<Self> {
        match s {
            "ADD" => Ok(Self::Add),
            "SUB" => Ok(Self::Subtract),
            "MUL" => Ok(Self::Multiply),
            "DIV" => Ok(Self::Divide),
            "SQUARE" => Ok(Self::Square),
            other => Err(RustrulesError::UnknownOperator(other.to_string())),
        }
    }

    pub fn evaluate(&self, a: i64, b: i64) -> Result<i64> {
        match self {
            Self::Add => Ok(a + b),
            Self::Subtract => Ok(a - b),
            Self::Multiply => Ok(a * b),
            Self::Divide => {
                if b == 0 {
                    return Err(RustrulesError::DivisionByZero);
                }
                Ok(a / b)
            }
            Self::Square => Ok(a * a),
        }
    }

    pub fn is_math_operator(s: &str) -> bool {
        Self::from_str(s).is_ok()
    }

    pub fn list() -> Vec<&'static str> {
        vec!["ADD", "SUB", "MUL", "DIV", "SQUARE"]
    }
}

impl fmt::Display for MathOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Add => write!(f, "ADD"),
            Self::Subtract => write!(f, "SUB"),
            Self::Multiply => write!(f, "MUL"),
            Self::Divide => write!(f, "DIV"),
            Self::Square => write!(f, "SQUARE"),
        }
    }
}

// ─── String Operators ───

/// String transformation operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StringOperator {
    TakeTill,
    ToUpper,
    ToLower,
}

impl StringOperator {
    pub fn from_str(s: &str) -> Result<Self> {
        match s {
            "TAKETILL" => Ok(Self::TakeTill),
            "TOUPPER" => Ok(Self::ToUpper),
            "TOLOWER" => Ok(Self::ToLower),
            other => Err(RustrulesError::UnknownOperator(other.to_string())),
        }
    }

    pub fn evaluate(&self, operand1: &str, operand2: &str) -> Result<String> {
        match self {
            Self::TakeTill => {
                // operand1 = delimiter, operand2 = input string
                Ok(operand2.split(operand1).next().unwrap_or("").to_string())
            }
            Self::ToUpper => Ok(operand1.to_uppercase()),
            Self::ToLower => Ok(operand1.to_lowercase()),
        }
    }

    pub fn is_string_operator(s: &str) -> bool {
        Self::from_str(s).is_ok()
    }

    pub fn list() -> Vec<&'static str> {
        vec!["TAKETILL", "TOUPPER", "TOLOWER"]
    }
}

impl fmt::Display for StringOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TakeTill => write!(f, "TAKETILL"),
            Self::ToUpper => write!(f, "TOUPPER"),
            Self::ToLower => write!(f, "TOLOWER"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ─── Comparison Operator Tests ───

    #[test]
    fn test_operator_from_str() {
        assert_eq!(Operator::from_str("IsEqualTo").unwrap(), Operator::IsEqualTo);
        assert_eq!(Operator::from_str("IsGreaterThan").unwrap(), Operator::IsGreaterThan);
        assert!(Operator::from_str("InvalidOp").is_err());
    }

    #[test]
    fn test_operator_display() {
        assert_eq!(format!("{}", Operator::IsEqualTo), "IsEqualTo");
        assert_eq!(format!("{}", Operator::IsGreaterThan), "IsGreaterThan");
    }

    #[test]
    fn test_equals() {
        assert!(Operator::IsEqualTo.evaluate("USA", "USA").unwrap());
        assert!(!Operator::IsEqualTo.evaluate("USA", "CANADA").unwrap());
    }

    #[test]
    fn test_not_equals() {
        assert!(Operator::IsNotEqualTo.evaluate("USA", "CANADA").unwrap());
        assert!(!Operator::IsNotEqualTo.evaluate("USA", "USA").unwrap());
    }

    #[test]
    fn test_greater_than() {
        assert!(Operator::IsGreaterThan.evaluate("20", "10").unwrap());
        assert!(!Operator::IsGreaterThan.evaluate("10", "10").unwrap());
        assert!(!Operator::IsGreaterThan.evaluate("5", "10").unwrap());
    }

    #[test]
    fn test_greater_than_or_equal() {
        assert!(Operator::IsGreaterThanOrEqualTo.evaluate("10", "10").unwrap());
        assert!(Operator::IsGreaterThanOrEqualTo.evaluate("11", "10").unwrap());
        assert!(!Operator::IsGreaterThanOrEqualTo.evaluate("9", "10").unwrap());
    }

    #[test]
    fn test_less_than() {
        assert!(Operator::IsLessThan.evaluate("5", "10").unwrap());
        assert!(!Operator::IsLessThan.evaluate("10", "10").unwrap());
    }

    #[test]
    fn test_less_than_or_equal() {
        assert!(Operator::IsLessThanOrEqualTo.evaluate("10", "10").unwrap());
        assert!(Operator::IsLessThanOrEqualTo.evaluate("9", "10").unwrap());
        assert!(!Operator::IsLessThanOrEqualTo.evaluate("11", "10").unwrap());
    }

    #[test]
    fn test_contains() {
        assert!(Operator::Contains.evaluate("hello world", "world").unwrap());
        assert!(!Operator::Contains.evaluate("hello world", "xyz").unwrap());
    }

    #[test]
    fn test_starts_with() {
        assert!(Operator::StartsWith.evaluate("hello world", "hello").unwrap());
        assert!(!Operator::StartsWith.evaluate("hello world", "world").unwrap());
    }

    #[test]
    fn test_ends_with() {
        assert!(Operator::EndsWith.evaluate("hello world", "world").unwrap());
        assert!(!Operator::EndsWith.evaluate("hello world", "hello").unwrap());
    }

    #[test]
    fn test_is_null() {
        assert!(Operator::IsNull.evaluate("", "").unwrap());
        assert!(!Operator::IsNull.evaluate("value", "").unwrap());
    }

    #[test]
    fn test_is_not_null() {
        assert!(Operator::IsNotNull.evaluate("value", "").unwrap());
        assert!(!Operator::IsNotNull.evaluate("", "").unwrap());
    }

    #[test]
    fn test_is_like() {
        assert!(Operator::IsLike.evaluate("SOUTH AMERICA", "^SOUTH.*").unwrap());
        assert!(!Operator::IsLike.evaluate("SOUTH AMERICA", "^NORTH.*").unwrap());
    }

    #[test]
    fn test_is_like_invalid_regex() {
        assert!(Operator::IsLike.evaluate("test", "[invalid").is_err());
    }

    #[test]
    fn test_is_true() {
        assert!(Operator::IsTrue.evaluate("", "true").unwrap());
        assert!(!Operator::IsTrue.evaluate("", "false").unwrap());
    }

    #[test]
    fn test_is_false() {
        assert!(!Operator::IsFalse.evaluate("", "true").unwrap());
        assert!(Operator::IsFalse.evaluate("", "false").unwrap());
    }

    #[test]
    fn test_invalid_number_comparison() {
        assert!(Operator::IsGreaterThan.evaluate("abc", "10").is_err());
    }

    // ─── Selector Tests ───

    #[test]
    fn test_selector_from_str() {
        assert_eq!(Selector::from_str("THIS").unwrap(), Selector::This);
        assert_eq!(Selector::from_str("ANY").unwrap(), Selector::Any);
        assert_eq!(Selector::from_str("ALL").unwrap(), Selector::All);
        assert!(Selector::from_str("INVALID").is_err());
    }

    #[test]
    fn test_selector_display() {
        assert_eq!(format!("{}", Selector::This), "THIS");
        assert_eq!(format!("{}", Selector::Any), "ANY");
        assert_eq!(format!("{}", Selector::All), "ALL");
    }

    // ─── Conjunction Tests ───

    #[test]
    fn test_conjunction_from_str() {
        assert_eq!(Conjunction::from_str("AND").unwrap(), Conjunction::And);
        assert_eq!(Conjunction::from_str("OR").unwrap(), Conjunction::Or);
        assert!(Conjunction::from_str("XOR").is_err());
    }

    #[test]
    fn test_conjunction_display() {
        assert_eq!(format!("{}", Conjunction::And), "AND");
        assert_eq!(format!("{}", Conjunction::Or), "OR");
    }

    // ─── Math Operator Tests ───

    #[test]
    fn test_math_add() {
        assert_eq!(MathOperator::Add.evaluate(16, 26).unwrap(), 42);
    }

    #[test]
    fn test_math_subtract() {
        assert_eq!(MathOperator::Subtract.evaluate(50, 8).unwrap(), 42);
    }

    #[test]
    fn test_math_multiply() {
        assert_eq!(MathOperator::Multiply.evaluate(6, 7).unwrap(), 42);
    }

    #[test]
    fn test_math_divide() {
        assert_eq!(MathOperator::Divide.evaluate(120, 6).unwrap(), 20);
    }

    #[test]
    fn test_math_divide_by_zero() {
        assert!(matches!(
            MathOperator::Divide.evaluate(10, 0),
            Err(RustrulesError::DivisionByZero)
        ));
    }

    #[test]
    fn test_math_square() {
        assert_eq!(MathOperator::Square.evaluate(16, 0).unwrap(), 256);
    }

    #[test]
    fn test_math_operator_from_str() {
        assert_eq!(MathOperator::from_str("ADD").unwrap(), MathOperator::Add);
        assert_eq!(MathOperator::from_str("MUL").unwrap(), MathOperator::Multiply);
        assert!(MathOperator::from_str("INVALID").is_err());
    }

    // ─── String Operator Tests ───

    #[test]
    fn test_string_taketill() {
        assert_eq!(
            StringOperator::TakeTill.evaluate("-", "SOUTH-EAST").unwrap(),
            "SOUTH"
        );
    }

    #[test]
    fn test_string_taketill_no_delimiter() {
        assert_eq!(
            StringOperator::TakeTill.evaluate("-", "SOUTH").unwrap(),
            "SOUTH"
        );
    }

    #[test]
    fn test_string_toupper() {
        assert_eq!(StringOperator::ToUpper.evaluate("hello", "").unwrap(), "HELLO");
    }

    #[test]
    fn test_string_tolower() {
        assert_eq!(StringOperator::ToLower.evaluate("HELLO", "").unwrap(), "hello");
    }

    #[test]
    fn test_string_operator_from_str() {
        assert_eq!(StringOperator::from_str("TAKETILL").unwrap(), StringOperator::TakeTill);
        assert!(StringOperator::from_str("INVALID").is_err());
    }
}
