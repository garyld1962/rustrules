# rustrules Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Port the gorules Go business rules engine to idiomatic Rust, fixing all known bugs and adding missing operators.

**Architecture:** Cargo workspace with `rustrules-core` (library) and `rustrules-server` (Axum binary). The core crate uses nom for DSL parsing, serde_json for JSON handling, and thiserror for errors. Expression evaluation uses trait objects.

**Tech Stack:** Rust 2021 edition, nom 7, serde/serde_json, thiserror, axum, tokio, tracing, regex

---

## Phase 0: Workspace Scaffold (on main, before team branches)

### Task 0.1: Initialize Cargo Workspace

**Files:**
- Create: `/home/gary/repos/rustrules/Cargo.toml`
- Create: `/home/gary/repos/rustrules/crates/rustrules-core/Cargo.toml`
- Create: `/home/gary/repos/rustrules/crates/rustrules-core/src/lib.rs`
- Create: `/home/gary/repos/rustrules/crates/rustrules-server/Cargo.toml`
- Create: `/home/gary/repos/rustrules/crates/rustrules-server/src/main.rs`
- Create: `/home/gary/repos/rustrules/tests/fixtures/rulez.json`
- Create: `/home/gary/repos/rustrules/tests/fixtures/test_data.json`
- Create: `/home/gary/repos/rustrules/.gitignore`

**Step 1: Create workspace root Cargo.toml**

```toml
# /home/gary/repos/rustrules/Cargo.toml
[workspace]
resolver = "2"
members = [
    "crates/rustrules-core",
    "crates/rustrules-server",
]
```

**Step 2: Create rustrules-core Cargo.toml**

```toml
# /home/gary/repos/rustrules/crates/rustrules-core/Cargo.toml
[package]
name = "rustrules-core"
version = "0.1.0"
edition = "2021"
description = "A business rules engine with a custom DSL for evaluating rules against JSON data"

[dependencies]
nom = "7"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"
regex = "1"
tracing = "0.1"

[dev-dependencies]
pretty_assertions = "1"
```

**Step 3: Create stub lib.rs**

```rust
// /home/gary/repos/rustrules/crates/rustrules-core/src/lib.rs
pub mod error;
pub mod operator;
pub mod value;
pub mod expr;
pub mod parser;
pub mod eval;
pub mod rule;
```

**Step 4: Create rustrules-server Cargo.toml**

```toml
# /home/gary/repos/rustrules/crates/rustrules-server/Cargo.toml
[package]
name = "rustrules-server"
version = "0.1.0"
edition = "2021"

[dependencies]
rustrules-core = { path = "../rustrules-core" }
axum = "0.8"
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tracing = "0.1"
tracing-subscriber = "0.3"
tower-http = { version = "0.6", features = ["trace"] }
```

**Step 5: Create stub main.rs**

```rust
// /home/gary/repos/rustrules/crates/rustrules-server/src/main.rs
fn main() {
    println!("rustrules-server - not yet implemented");
}
```

**Step 6: Create test fixtures**

Copy `/home/gary/repos/gorules/rulez.json` to `/home/gary/repos/rustrules/tests/fixtures/rulez.json`:
```json
{
    "is-country-canada": "country IsEqualTo 'CANADA'",
    "is-country-USA": "country IsEqualTo 'USA'"
}
```

Copy test data to `/home/gary/repos/rustrules/tests/fixtures/test_data.json`:
```json
{
  "id": 25,
  "zip5": 33076,
  "zip3": 333,
  "state": "FL",
  "country": "USA",
  "subtotal": 25.00,
  "promoamount": 1.00,
  "orderItems": [
    {
      "id": 3,
      "productId": 34354,
      "quantity": 3,
      "warehouse": "",
      "name": "test product 1",
      "availableInventory": "",
      "promos": []
    }
  ],
  "promos": []
}
```

**Step 7: Create .gitignore**

```
/target
Cargo.lock
```

**Step 8: Verify workspace compiles**

Run: `cd /home/gary/repos/rustrules && cargo check`
Expected: Compilation errors (missing modules) — that's OK, we just need valid Cargo.toml structure.

**Step 9: Commit**

```bash
cd /home/gary/repos/rustrules
git add Cargo.toml crates/ tests/fixtures/ .gitignore
git commit -m "scaffold: initialize Cargo workspace with core and server crates"
```

---

## Team Core: rustrules-core Library

**Crate path:** `/home/gary/repos/rustrules/crates/rustrules-core/`
**Source path:** `/home/gary/repos/rustrules/crates/rustrules-core/src/`

### Task C1: Error Types

**Files:**
- Create: `/home/gary/repos/rustrules/crates/rustrules-core/src/error.rs`

**Step 1: Write error.rs**

```rust
// /home/gary/repos/rustrules/crates/rustrules-core/src/error.rs
use std::fmt;

/// All errors that can occur in the rustrules engine.
#[derive(Debug, thiserror::Error)]
pub enum RustrulesError {
    #[error("Parse error: {0}")]
    Parse(String),

    #[error("Evaluation error: {0}")]
    Eval(String),

    #[error("Type mismatch: expected {expected}, got {got}")]
    TypeMismatch { expected: String, got: String },

    #[error("Division by zero")]
    DivisionByZero,

    #[error("Unknown operator: {0}")]
    UnknownOperator(String),

    #[error("Unknown selector: {0}")]
    UnknownSelector(String),

    #[error("Unknown conjunction: {0}")]
    UnknownConjunction(String),

    #[error("Path not found: {0}")]
    PathNotFound(String),

    #[error("Invalid regex: {0}")]
    InvalidRegex(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, RustrulesError>;
```

**Step 2: Verify it compiles**

Run: `cd /home/gary/repos/rustrules && cargo check -p rustrules-core 2>&1 | head -5`
Expected: May still fail due to missing modules — that's fine, we create them next.

**Step 3: Commit**

```bash
cd /home/gary/repos/rustrules
git add crates/rustrules-core/src/error.rs
git commit -m "feat(core): add RustrulesError type with thiserror"
```

### Task C2: Operator Enums

**Files:**
- Create: `/home/gary/repos/rustrules/crates/rustrules-core/src/operator.rs`

**Step 1: Write operator.rs with all enums and their implementations**

```rust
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
```

**Step 2: Verify tests compile and pass**

Run: `cd /home/gary/repos/rustrules && cargo test -p rustrules-core -- operator`
Expected: All operator tests pass.

**Step 3: Commit**

```bash
cd /home/gary/repos/rustrules
git add crates/rustrules-core/src/operator.rs
git commit -m "feat(core): add all operator enums with evaluate methods and tests"
```

### Task C3: Value Types

**Files:**
- Create: `/home/gary/repos/rustrules/crates/rustrules-core/src/value.rs`

**Step 1: Write value.rs**

```rust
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
```

**Step 2: Run tests**

Run: `cd /home/gary/repos/rustrules && cargo test -p rustrules-core -- value`
Expected: All value tests pass.

**Step 3: Commit**

```bash
cd /home/gary/repos/rustrules
git add crates/rustrules-core/src/value.rs
git commit -m "feat(core): add Value types with JSON path traversal and expression evaluation"
```

### Task C4: Expression Types

**Files:**
- Create: `/home/gary/repos/rustrules/crates/rustrules-core/src/expr/mod.rs`
- Create: `/home/gary/repos/rustrules/crates/rustrules-core/src/expr/rule_expr.rs`
- Create: `/home/gary/repos/rustrules/crates/rustrules-core/src/expr/conjunction_expr.rs`
- Create: `/home/gary/repos/rustrules/crates/rustrules-core/src/expr/boolean_expr.rs`

**Step 1: Create expr/mod.rs**

```rust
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
```

**Step 2: Create expr/boolean_expr.rs**

```rust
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
```

**Step 3: Create expr/rule_expr.rs**

```rust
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
```

**Step 4: Create expr/conjunction_expr.rs**

```rust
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

    pub fn add(mut self, expr: Box<dyn Expression>) -> Self {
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
            .add(Box::new(BooleanExpression(true)))
            .add(Box::new(BooleanExpression(true)));
        assert!(expr.evaluate(&json!({})).unwrap());
    }

    #[test]
    fn test_and_one_false() {
        let expr = ConjunctionExpression::new(Conjunction::And)
            .add(Box::new(BooleanExpression(true)))
            .add(Box::new(BooleanExpression(false)));
        assert!(!expr.evaluate(&json!({})).unwrap());
    }

    #[test]
    fn test_or_one_true() {
        let expr = ConjunctionExpression::new(Conjunction::Or)
            .add(Box::new(BooleanExpression(false)))
            .add(Box::new(BooleanExpression(true)));
        assert!(expr.evaluate(&json!({})).unwrap());
    }

    #[test]
    fn test_or_both_false() {
        let expr = ConjunctionExpression::new(Conjunction::Or)
            .add(Box::new(BooleanExpression(false)))
            .add(Box::new(BooleanExpression(false)));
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
```

**Step 5: Run tests**

Run: `cd /home/gary/repos/rustrules && cargo test -p rustrules-core -- expr`
Expected: All expression tests pass.

**Step 6: Commit**

```bash
cd /home/gary/repos/rustrules
git add crates/rustrules-core/src/expr/
git commit -m "feat(core): add Expression trait with RuleExpression, ConjunctionExpression, BooleanExpression"
```

### Task C5: DSL Parser

**Files:**
- Create: `/home/gary/repos/rustrules/crates/rustrules-core/src/parser/mod.rs`
- Create: `/home/gary/repos/rustrules/crates/rustrules-core/src/parser/tokens.rs`

**Step 1: Create parser/tokens.rs — low-level tokenization utilities**

```rust
// /home/gary/repos/rustrules/crates/rustrules-core/src/parser/tokens.rs

/// Encode spaces within quoted strings and pipe expressions so they
/// survive space-based splitting. Uses `!+!` as the space placeholder
/// (same encoding the Go version used).
pub fn encode_string(input: &str) -> String {
    let after_quotes = encode_delimited(input, '\'');
    encode_delimited(&after_quotes, '|')
}

/// Decode the `!+!` placeholder back to spaces.
pub fn decode_space(input: &str) -> String {
    input.replace("!+!", " ")
}

fn encode_delimited(input: &str, delimiter: char) -> String {
    let mut result = String::new();
    let mut inside = false;

    for ch in input.chars() {
        if ch == delimiter {
            inside = !inside;
            result.push(ch);
        } else if inside && ch == ' ' {
            result.push_str("!+!");
        } else {
            result.push(ch);
        }
    }
    result
}

/// Split by spaces, trimming empty parts.
pub fn split_with_space(input: &str) -> Vec<String> {
    input
        .split(' ')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Split by newlines, trimming each line.
pub fn split_into_lines(input: &str) -> Vec<String> {
    input
        .lines()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_quoted_spaces() {
        let result = encode_string("country IsEqualTo 'SOUTH A'");
        assert_eq!(result, "country IsEqualTo 'SOUTH!+!A'");
    }

    #[test]
    fn test_encode_pipe_spaces() {
        let result = encode_string("|TAKETILL '-' 'SOUTH-'|");
        assert_eq!(result, "|TAKETILL!+!'-'!+!'SOUTH-'|");
    }

    #[test]
    fn test_decode_space() {
        assert_eq!(decode_space("SOUTH!+!A"), "SOUTH A");
    }

    #[test]
    fn test_split_with_space() {
        let result = split_with_space("country IsEqualTo 'USA'");
        assert_eq!(result, vec!["country", "IsEqualTo", "'USA'"]);
    }

    #[test]
    fn test_split_into_lines() {
        let input = "line1\n  line2  \n\nline3";
        let result = split_into_lines(input);
        assert_eq!(result, vec!["line1", "line2", "line3"]);
    }
}
```

**Step 2: Create parser/mod.rs — the main parser**

```rust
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
```

**Step 3: Run tests**

Run: `cd /home/gary/repos/rustrules && cargo test -p rustrules-core -- parser`
Expected: All parser tests pass.

**Step 4: Commit**

```bash
cd /home/gary/repos/rustrules
git add crates/rustrules-core/src/parser/
git commit -m "feat(core): add DSL parser with space-based and precedence-based parsing"
```

### Task C6: Evaluation Engine

**Files:**
- Create: `/home/gary/repos/rustrules/crates/rustrules-core/src/eval.rs`

**Step 1: Write eval.rs**

```rust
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
```

**Step 2: Run tests**

Run: `cd /home/gary/repos/rustrules && cargo test -p rustrules-core -- eval`
Expected: All evaluation tests pass.

**Step 3: Commit**

```bash
cd /home/gary/repos/rustrules
git add crates/rustrules-core/src/eval.rs
git commit -m "feat(core): add evaluation engine with expression folding"
```

### Task C7: Rule Processor

**Files:**
- Create: `/home/gary/repos/rustrules/crates/rustrules-core/src/rule.rs`

**Step 1: Write rule.rs**

```rust
// /home/gary/repos/rustrules/crates/rustrules-core/src/rule.rs
use crate::error::{Result, RustrulesError};
use crate::eval;
use serde_json::Value as JsonValue;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// The result of processing rules.
#[derive(Debug, Clone, PartialEq)]
pub enum RuleResult {
    Single(bool),
    List(Vec<bool>),
    Named(HashMap<String, bool>),
}

/// Describes where to load rules from.
#[derive(Debug, Clone)]
pub enum RuleSource {
    /// A raw DSL rule string.
    Text(String),
    /// A rule name to look up from a rules JSON file.
    File { name: String, path: PathBuf },
    /// Multiple rule strings or file names.
    Collection(Vec<String>),
    /// Named rules (key → rule string or file name).
    ObjectCollection(HashMap<String, String>),
}

/// Process rules from the given source against JSON data.
pub fn process_rules(source: &RuleSource, data: &JsonValue) -> Result<RuleResult> {
    match source {
        RuleSource::Text(rule) => {
            let result = eval::evaluate_rules(rule, data)?;
            Ok(RuleResult::Single(result))
        }
        RuleSource::File { name, path } => {
            let rule = load_rule_from_file(name, path)?;
            if rule.is_empty() {
                return Ok(RuleResult::Single(false));
            }
            let result = eval::evaluate_rules(&rule, data)?;
            Ok(RuleResult::Single(result))
        }
        RuleSource::Collection(rules) => {
            let mut results = Vec::new();
            for rule_input in rules {
                let resolved = resolve_rule(rule_input, None)?;
                let result = eval::evaluate_rules(&resolved, data)?;
                results.push(result);
            }
            Ok(RuleResult::List(results))
        }
        RuleSource::ObjectCollection(rules) => {
            let mut results = HashMap::new();
            for (key, rule_input) in rules {
                let resolved = resolve_rule(rule_input, None)?;
                let result = eval::evaluate_rules(&resolved, data)?;
                results.insert(key.clone(), result);
            }
            Ok(RuleResult::Named(results))
        }
    }
}

/// Determine if a string is a DSL rule (contains spaces) or a file reference name.
fn resolve_rule(input: &str, rules_file: Option<&Path>) -> Result<String> {
    if input.contains(' ') {
        // It's a DSL rule string
        Ok(input.to_string())
    } else {
        // It's a rule name to look up from a file
        let default_path = default_rules_path();
        let path = rules_file.unwrap_or(&default_path);
        load_rule_from_file(input, path)
    }
}

/// Load a named rule from a JSON rules file.
fn load_rule_from_file(name: &str, path: &Path) -> Result<String> {
    let content = std::fs::read_to_string(path).map_err(RustrulesError::Io)?;
    let parsed: JsonValue = serde_json::from_str(&content).map_err(|e| {
        RustrulesError::Parse(format!("Failed to parse rules file: {}", e))
    })?;

    match parsed.get(name) {
        Some(JsonValue::String(rule)) => Ok(rule.clone()),
        Some(other) => Ok(other.to_string()),
        None => Ok(String::new()),
    }
}

/// Get the default rules file path. Checks RUSTRULES_FILE_PATH env var,
/// falls back to "./rulez.json".
fn default_rules_path() -> PathBuf {
    std::env::var("RUSTRULES_FILE_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("./rulez.json"))
}

/// Convenience: create a RuleSource from a dynamic input (like the Go NewRuleProcessor).
pub fn rule_source_from_input(input: RuleInput) -> RuleSource {
    match input {
        RuleInput::Single(s) => {
            if s.contains(' ') {
                RuleSource::Text(s)
            } else {
                RuleSource::File {
                    name: s,
                    path: default_rules_path(),
                }
            }
        }
        RuleInput::Collection(v) => RuleSource::Collection(v),
        RuleInput::Named(m) => RuleSource::ObjectCollection(m),
    }
}

/// Input types for creating rule sources (mirrors the Go API's polymorphic input).
#[derive(Debug, Clone)]
pub enum RuleInput {
    Single(String),
    Collection(Vec<String>),
    Named(HashMap<String, String>),
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::io::Write;

    fn test_data() -> JsonValue {
        json!({
            "country": "CANADA",
            "state": "FL"
        })
    }

    #[test]
    fn test_process_text_rule() {
        let source = RuleSource::Text("country IsEqualTo 'CANADA'".to_string());
        let result = process_rules(&source, &test_data()).unwrap();
        assert_eq!(result, RuleResult::Single(true));
    }

    #[test]
    fn test_process_text_rule_false() {
        let source = RuleSource::Text("country IsEqualTo 'USA'".to_string());
        let result = process_rules(&source, &test_data()).unwrap();
        assert_eq!(result, RuleResult::Single(false));
    }

    #[test]
    fn test_process_collection() {
        let source = RuleSource::Collection(vec![
            "country IsEqualTo 'CANADA'".to_string(),
            "country IsEqualTo 'USA'".to_string(),
        ]);
        let result = process_rules(&source, &test_data()).unwrap();
        assert_eq!(result, RuleResult::List(vec![true, false]));
    }

    #[test]
    fn test_process_named_collection() {
        let mut rules = HashMap::new();
        rules.insert("check_canada".to_string(), "country IsEqualTo 'CANADA'".to_string());
        rules.insert("check_usa".to_string(), "country IsEqualTo 'USA'".to_string());
        let source = RuleSource::ObjectCollection(rules);
        let result = process_rules(&source, &test_data()).unwrap();
        match result {
            RuleResult::Named(map) => {
                assert_eq!(map["check_canada"], true);
                assert_eq!(map["check_usa"], false);
            }
            _ => panic!("Expected Named result"),
        }
    }

    #[test]
    fn test_process_file_rule() {
        // Create a temporary rules file
        let dir = std::env::temp_dir().join("rustrules_test");
        std::fs::create_dir_all(&dir).unwrap();
        let file_path = dir.join("test_rulez.json");
        let mut f = std::fs::File::create(&file_path).unwrap();
        write!(f, r#"{{"is-country-canada": "country IsEqualTo 'CANADA'"}}"#).unwrap();

        let source = RuleSource::File {
            name: "is-country-canada".to_string(),
            path: file_path.clone(),
        };
        let result = process_rules(&source, &test_data()).unwrap();
        assert_eq!(result, RuleResult::Single(true));

        // Cleanup
        std::fs::remove_file(file_path).ok();
    }

    #[test]
    fn test_rule_source_from_input_text() {
        let input = RuleInput::Single("country IsEqualTo 'CANADA'".to_string());
        let source = rule_source_from_input(input);
        assert!(matches!(source, RuleSource::Text(_)));
    }

    #[test]
    fn test_rule_source_from_input_file() {
        let input = RuleInput::Single("is-country-canada".to_string());
        let source = rule_source_from_input(input);
        assert!(matches!(source, RuleSource::File { .. }));
    }
}
```

**Step 2: Run tests**

Run: `cd /home/gary/repos/rustrules && cargo test -p rustrules-core -- rule`
Expected: All rule tests pass.

**Step 3: Commit**

```bash
cd /home/gary/repos/rustrules
git add crates/rustrules-core/src/rule.rs
git commit -m "feat(core): add rule processor with file, collection, and named rule support"
```

### Task C8: Public API (lib.rs)

**Files:**
- Modify: `/home/gary/repos/rustrules/crates/rustrules-core/src/lib.rs`

**Step 1: Update lib.rs with re-exports**

```rust
// /home/gary/repos/rustrules/crates/rustrules-core/src/lib.rs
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
```

**Step 2: Verify full crate compiles and all tests pass**

Run: `cd /home/gary/repos/rustrules && cargo test -p rustrules-core`
Expected: All tests pass (operators, values, expressions, parser, eval, rules).

**Step 3: Commit**

```bash
cd /home/gary/repos/rustrules
git add crates/rustrules-core/src/lib.rs
git commit -m "feat(core): wire up public API with re-exports"
```

---

## Team Server: rustrules-server Binary

**Crate path:** `/home/gary/repos/rustrules/crates/rustrules-server/`

### Task S1: Server Models

**Files:**
- Create: `/home/gary/repos/rustrules/crates/rustrules-server/src/models.rs`

**Step 1: Write models.rs**

```rust
// /home/gary/repos/rustrules/crates/rustrules-server/src/models.rs
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Request body for the /rule endpoint.
#[derive(Debug, Deserialize)]
pub struct RuleRequest {
    pub rule: RuleInput,
    pub data: serde_json::Value,
}

/// Polymorphic rule input: a single string, a list, or a named map.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum RuleInput {
    Named(HashMap<String, String>),
    Collection(Vec<String>),
    Single(String),
}

/// Request body for the /expression endpoint.
#[derive(Debug, Deserialize)]
pub struct ExpressionRequest {
    pub expression: String,
    #[serde(default)]
    pub data: serde_json::Value,
}

/// Successful response wrapper.
#[derive(Debug, Serialize)]
pub struct SuccessResponse<T: Serialize> {
    pub result: T,
}

/// Error response.
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

/// Operator list response.
#[derive(Debug, Serialize)]
pub struct OperatorListResponse {
    pub operators: Vec<String>,
}

/// Health check response.
#[derive(Debug, Serialize)]
pub struct StatusResponse {
    pub status: String,
}
```

**Step 2: Commit**

```bash
cd /home/gary/repos/rustrules
git add crates/rustrules-server/src/models.rs
git commit -m "feat(server): add request/response model types"
```

### Task S2: Route Handlers

**Files:**
- Create: `/home/gary/repos/rustrules/crates/rustrules-server/src/routes.rs`

**Step 1: Write routes.rs**

```rust
// /home/gary/repos/rustrules/crates/rustrules-server/src/routes.rs
use axum::{
    extract::Json,
    http::StatusCode,
    response::IntoResponse,
};
use rustrules_core::{self, MathOperator, StringOperator, Operator, Value, RuleInput as CoreRuleInput, rule_source_from_input, process_rules};
use crate::models::*;
use std::collections::HashMap;

pub async fn status() -> impl IntoResponse {
    Json(StatusResponse {
        status: "Service running".to_string(),
    })
}

pub async fn math_operators() -> impl IntoResponse {
    Json(OperatorListResponse {
        operators: MathOperator::list().into_iter().map(String::from).collect(),
    })
}

pub async fn string_operators() -> impl IntoResponse {
    Json(OperatorListResponse {
        operators: StringOperator::list().into_iter().map(String::from).collect(),
    })
}

pub async fn comparison_operators() -> impl IntoResponse {
    Json(OperatorListResponse {
        operators: Operator::list().into_iter().map(String::from).collect(),
    })
}

pub async fn evaluate_rule(
    Json(payload): Json<RuleRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    let core_input = match payload.rule {
        RuleInput::Single(s) => CoreRuleInput::Single(s),
        RuleInput::Collection(v) => CoreRuleInput::Collection(v),
        RuleInput::Named(m) => CoreRuleInput::Named(m),
    };

    let source = rule_source_from_input(core_input);
    match process_rules(&source, &payload.data) {
        Ok(result) => {
            let json_result = match result {
                rustrules_core::RuleResult::Single(b) => serde_json::json!({"result": b}),
                rustrules_core::RuleResult::List(v) => serde_json::json!({"result": v}),
                rustrules_core::RuleResult::Named(m) => serde_json::json!({"result": m}),
            };
            Ok(Json(json_result))
        }
        Err(e) => Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(ErrorResponse {
                error: e.to_string(),
            }),
        )),
    }
}

pub async fn evaluate_expression(
    Json(payload): Json<ExpressionRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    let value = Value::parse(&payload.expression);
    match value.evaluate(&payload.data) {
        Ok(result) => Ok(Json(SuccessResponse { result })),
        Err(e) => Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(ErrorResponse {
                error: e.to_string(),
            }),
        )),
    }
}
```

**Step 2: Commit**

```bash
cd /home/gary/repos/rustrules
git add crates/rustrules-server/src/routes.rs
git commit -m "feat(server): add Axum route handlers for all endpoints"
```

### Task S3: Server Main with Graceful Shutdown

**Files:**
- Modify: `/home/gary/repos/rustrules/crates/rustrules-server/src/main.rs`

**Step 1: Write main.rs**

```rust
// /home/gary/repos/rustrules/crates/rustrules-server/src/main.rs
mod models;
mod routes;

use axum::{
    Router,
    routing::{get, post},
};
use tokio::signal;
use tracing_subscriber;

#[tokio::main]
async fn main() {
    tracing_subscriber::init();

    let host = std::env::var("RUSTRULES_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let port = std::env::var("RUSTRULES_PORT")
        .or_else(|_| std::env::var("PORT"))
        .unwrap_or_else(|_| "8080".to_string());

    let app = Router::new()
        .route("/status", get(routes::status))
        .route("/operators/math", get(routes::math_operators))
        .route("/operators/string", get(routes::string_operators))
        .route("/operators/comparison", get(routes::comparison_operators))
        .route("/rule", post(routes::evaluate_rule))
        .route("/expression", post(routes::evaluate_expression));

    let addr = format!("{}:{}", host, port);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    tracing::info!("Starting rustrules-server on {}", addr);

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();

    tracing::info!("Server shut down");
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c().await.expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
```

**Step 2: Verify it compiles**

Run: `cd /home/gary/repos/rustrules && cargo build -p rustrules-server`
Expected: Successful build.

**Step 3: Commit**

```bash
cd /home/gary/repos/rustrules
git add crates/rustrules-server/src/main.rs
git commit -m "feat(server): add Axum server with graceful shutdown"
```

---

## Team Tests: Integration Tests

**Test path:** `/home/gary/repos/rustrules/tests/`

### Task T1: Evaluator Integration Tests

**Files:**
- Create: `/home/gary/repos/rustrules/tests/evaluator_tests.rs`

**Step 1: Write evaluator_tests.rs**

```rust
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
```

**Step 2: Run tests**

Run: `cd /home/gary/repos/rustrules && cargo test --test evaluator_tests`
Expected: All integration tests pass.

**Step 3: Commit**

```bash
cd /home/gary/repos/rustrules
git add tests/evaluator_tests.rs
git commit -m "test: add comprehensive evaluator integration tests"
```

### Task T2: Rule Processor Integration Tests

**Files:**
- Create: `/home/gary/repos/rustrules/tests/rule_processor_tests.rs`

**Step 1: Write rule_processor_tests.rs**

```rust
// /home/gary/repos/rustrules/tests/rule_processor_tests.rs
use rustrules_core::{process_rules, RuleSource, RuleResult};
use serde_json::json;
use std::collections::HashMap;
use std::io::Write;

fn test_data() -> serde_json::Value {
    json!({
        "country": "CANADA",
        "state": "FL"
    })
}

#[test]
fn test_text_rule_true() {
    let source = RuleSource::Text("country IsEqualTo 'CANADA'".to_string());
    assert_eq!(
        process_rules(&source, &test_data()).unwrap(),
        RuleResult::Single(true)
    );
}

#[test]
fn test_text_rule_false() {
    let source = RuleSource::Text("country IsEqualTo 'USA'".to_string());
    assert_eq!(
        process_rules(&source, &test_data()).unwrap(),
        RuleResult::Single(false)
    );
}

#[test]
fn test_collection_rules() {
    let source = RuleSource::Collection(vec![
        "country IsEqualTo 'CANADA'".to_string(),
        "country IsEqualTo 'USA'".to_string(),
        "state IsEqualTo 'FL'".to_string(),
    ]);
    assert_eq!(
        process_rules(&source, &test_data()).unwrap(),
        RuleResult::List(vec![true, false, true])
    );
}

#[test]
fn test_named_rules() {
    let mut rules = HashMap::new();
    rules.insert("is_canada".to_string(), "country IsEqualTo 'CANADA'".to_string());
    rules.insert("is_usa".to_string(), "country IsEqualTo 'USA'".to_string());
    let source = RuleSource::ObjectCollection(rules);
    let result = process_rules(&source, &test_data()).unwrap();
    match result {
        RuleResult::Named(map) => {
            assert_eq!(map["is_canada"], true);
            assert_eq!(map["is_usa"], false);
        }
        _ => panic!("Expected Named result"),
    }
}

#[test]
fn test_file_rule() {
    let dir = std::env::temp_dir().join("rustrules_integration_test");
    std::fs::create_dir_all(&dir).unwrap();
    let file_path = dir.join("rulez.json");
    let mut f = std::fs::File::create(&file_path).unwrap();
    write!(
        f,
        r#'{{"is-country-canada": "country IsEqualTo 'CANADA'", "is-country-USA": "country IsEqualTo 'USA'"}}'#
    ).unwrap();

    let source = RuleSource::File {
        name: "is-country-canada".to_string(),
        path: file_path.clone(),
    };
    assert_eq!(
        process_rules(&source, &test_data()).unwrap(),
        RuleResult::Single(true)
    );

    std::fs::remove_file(file_path).ok();
    std::fs::remove_dir(dir).ok();
}
```

**Step 2: Run tests**

Run: `cd /home/gary/repos/rustrules && cargo test --test rule_processor_tests`
Expected: All tests pass.

**Step 3: Commit**

```bash
cd /home/gary/repos/rustrules
git add tests/rule_processor_tests.rs
git commit -m "test: add rule processor integration tests"
```

---

## Merge Order

1. **Team Core** merges first (all other teams depend on it)
2. **Team Server** merges second
3. **Team Tests** merges third (integration tests validate the merged codebase)

After all merges, run: `cd /home/gary/repos/rustrules && cargo test`
Expected: All unit and integration tests pass.

---

## Post-Merge Verification

After all teams merge to main:

```bash
cd /home/gary/repos/rustrules
cargo test                    # All tests pass
cargo build --release         # Release build succeeds
cargo clippy                  # No warnings
```
