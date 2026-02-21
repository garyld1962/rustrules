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
