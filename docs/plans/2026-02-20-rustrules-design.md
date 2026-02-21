# rustrules — Rust Business Rules Engine

**Date**: 2026-02-20
**Status**: Approved
**Origin**: Clean reimplementation of [gorules](~/repos/gorules) (Go business rules engine)

## Overview

rustrules is a Rust port of the gorules business rules engine. It evaluates a custom DSL against JSON data to produce boolean results. The port fixes all 12+ known bugs in the Go original, adds 15 missing operators, and uses idiomatic Rust patterns.

## Decisions

| Decision | Choice | Rationale |
|----------|--------|-----------|
| Project name | `rustrules` | Matches repo directory |
| Structure | Cargo workspace | Clean library/binary separation |
| HTTP framework | Axum | Ergonomic, Tokio-native, well-maintained |
| Parser | nom | Industry-standard Rust parser combinators |
| Error handling | thiserror | Custom error enum, no panics |
| JSON | serde + serde_json | Standard Rust JSON handling |
| Expression model | Trait objects (`Box<dyn Expression>`) | Extensible, matches Go interface pattern |

## Architecture

```
rustrules/
├── Cargo.toml                    # workspace root
├── crates/
│   ├── rustrules-core/           # library crate
│   │   ├── src/
│   │   │   ├── lib.rs            # public API re-exports
│   │   │   ├── error.rs          # RustrulesError enum
│   │   │   ├── parser/
│   │   │   │   ├── mod.rs        # parse_rule() entry point
│   │   │   │   ├── statement.rs  # statement parsing
│   │   │   │   ├── value.rs      # value/expression parsing
│   │   │   │   └── tokens.rs     # token-level parsers
│   │   │   ├── expr/
│   │   │   │   ├── mod.rs        # Expression trait + types
│   │   │   │   ├── rule.rs       # RuleExpression
│   │   │   │   ├── conjunction.rs # ConjunctionExpression
│   │   │   │   └── boolean.rs    # BooleanExpression
│   │   │   ├── value.rs          # Value enum + evaluate
│   │   │   ├── operator.rs       # Operator, MathOperator, StringOperator, Selector, Conjunction
│   │   │   ├── eval.rs           # EvalContext + evaluate()
│   │   │   └── rule.rs           # Rule, RuleSource, RuleResult, process_rules()
│   │   └── Cargo.toml
│   └── rustrules-server/         # binary crate
│       ├── src/
│       │   ├── main.rs           # Axum server setup
│       │   ├── routes.rs         # route handlers
│       │   └── models.rs         # request/response types
│       └── Cargo.toml
├── tests/                        # integration tests
│   ├── evaluator_tests.rs
│   ├── parser_tests.rs
│   └── fixtures/
│       ├── rulez.json
│       └── test_data.json
├── benches/                      # benchmarks
└── docs/
```

## Type System

### Core Types

```rust
// Expression trait — all evaluable items implement this
pub trait Expression: std::fmt::Debug {
    fn evaluate(&self, ctx: &EvalContext) -> Result<bool, RustrulesError>;
}

// Concrete expression types
pub struct RuleExpression {
    pub selector: Selector,
    pub source: Value,
    pub operator: Operator,
    pub target: Value,
}

pub struct ConjunctionExpression {
    pub conjunction: Conjunction,
    pub left: Box<dyn Expression>,
    pub right: Box<dyn Expression>,
}

pub struct BooleanExpression(pub bool);

// Value enum
pub enum Value {
    Constant(String),
    Path(String),
    MathExpr { operator: MathOperator, args: Vec<Value> },
    StringExpr { operator: StringOperator, args: Vec<Value> },
}
```

### Operator Enums

```rust
pub enum Operator {
    IsEqualTo, IsNotEqualTo,
    IsGreaterThan, IsGreaterThanOrEqualTo,
    IsLessThan, IsLessThanOrEqualTo,
    Contains, StartsWith, EndsWith,
    IsNull, IsNotNull,
    In, NotIn,
    IsLike, IsNotLike,  // regex
    IsTrue, IsFalse,
}

pub enum Selector { This, Any, All }
pub enum Conjunction { And, Or }
pub enum MathOperator { Add, Subtract, Multiply, Divide, Square }
pub enum StringOperator { TakeTill, ToUpper, ToLower }
```

### Error Type

```rust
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
    #[error("Path not found: {0}")]
    PathNotFound(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}
```

### Rule Processing

```rust
pub struct Rule {
    pub expressions: Vec<Box<dyn Expression>>,
}

pub enum RuleSource {
    Text(String),
    File(PathBuf),
    Collection(Vec<String>),
    ObjectCollection(HashMap<String, String>),
}

pub enum RuleResult {
    Single(bool),
    List(Vec<bool>),
    Named(HashMap<String, bool>),
}

pub fn process_rules(source: RuleSource, data: &serde_json::Value) -> Result<RuleResult, RustrulesError>;
```

## HTTP API

| Method | Path | Description |
|--------|------|-------------|
| GET | `/status` | Health check → `{"status": "ok"}` |
| GET | `/operators/math` | List math operators |
| GET | `/operators/string` | List string operators |
| GET | `/operators/comparison` | List comparison operators (NEW) |
| POST | `/rule` | Evaluate rule(s) against data |
| POST | `/expression` | Evaluate a value expression |

### Request/Response Types

```rust
#[derive(Deserialize)]
struct RuleRequest {
    rule: RuleInput,
    data: serde_json::Value,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RuleInput {
    Single(String),
    Collection(Vec<String>),
    Named(HashMap<String, String>),
}

#[derive(Serialize)]
struct ErrorResponse { error: String, code: u16 }
```

Config: `RUSTRULES_HOST` (default `0.0.0.0`), `RUSTRULES_PORT` (default `8080`).

## DSL Syntax

```
// Simple comparison
country IsEqualTo 'USA'

// Path comparison
country IsEqualTo state

// Array selectors
ALL orderItems.weight IsEqualTo '11'
ANY orderItems.availableInventory IsEqualTo 'NC'

// Conjunctions
country IsEqualTo 'USA' AND state IsEqualTo 'FL'
country IsEqualTo 'CANADA' OR state IsEqualTo 'TX'

// Multi-line with precedence
country IsEqualTo 'CANADA'
    AND country IsEqualTo 'USA'
    OR state IsEqualTo 'FL'

// Math expressions
'10' IsEqualTo |ADD 5 5|

// String expressions
'SOUTH' IsEqualTo |TAKETILL '-' 'SOUTH-'|
```

## Bugs Fixed vs Go Original

1. `IsGreaterThanOrEqualTo` uses `>=` (Go used `>`)
2. `IsLessThanOrEqualTo` uses `<=` (Go used `<`)
3. `IsFalse` correctly negates (Go returned same as `IsTrue`)
4. Path traversal uses `.` separator (Go used `,`)
5. All operators wired into dispatch (Go had nil panic for `IsGreaterThan`)
6. Division by zero returns `Err(DivisionByZero)` (Go panicked)
7. Type-safe value handling via serde (Go had unsafe type assertions)
8. `Path::evaluate` handles non-string JSON values (Go panicked)
9. No `process::exit` in library code (Go had `os.Exit(1)`)
10. Empty expression slices return `Err` (Go panicked on index)
11. No debug print statements (Go had 40+ `fmt.Println`)
12. All 15 missing operators implemented

## Team Split

| Team | Scope | Crate |
|------|-------|-------|
| Core | Parser, expression tree, evaluator, operators, values, errors | `rustrules-core` |
| Server | Axum HTTP API, request/response models, server config | `rustrules-server` |
| Tests | Integration tests, test data, benchmarks | `tests/`, `benches/` |

Merge order: Core → Server → Tests (dependency chain).
