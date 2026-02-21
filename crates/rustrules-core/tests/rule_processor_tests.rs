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
        r##"{{"is-country-canada": "country IsEqualTo 'CANADA'", "is-country-USA": "country IsEqualTo 'USA'"}}"##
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
