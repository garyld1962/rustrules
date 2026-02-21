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
