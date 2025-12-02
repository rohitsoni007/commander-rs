//! Utility functions for the CLI tool

use crate::core::error::CliError;
use crate::core::command::Command;

/// Converts a string to camelCase
pub fn to_camel_case(input: &str) -> String {
    let mut result = String::new();
    let mut capitalize_next = false;
    
    for ch in input.chars() {
        if ch == '-' || ch == '_' {
            capitalize_next = true;
        } else if capitalize_next {
            result.push(ch.to_uppercase().next().unwrap_or(ch));
            capitalize_next = false;
        } else {
            result.push(ch);
        }
    }
    
    result
}

/// Converts a string to kebab-case
pub fn to_kebab_case(input: &str) -> String {
    let mut result = String::new();
    let mut first = true;
    
    for ch in input.chars() {
        if ch.is_uppercase() && !first {
            result.push('-');
            result.push(ch.to_lowercase().next().unwrap_or(ch));
        } else {
            result.push(ch.to_lowercase().next().unwrap_or(ch));
        }
        first = false;
    }
    
    result
}

/// Strips the surrounding brackets from an argument name
pub fn strip_brackets(input: &str) -> &str {
    if input.starts_with('<') && input.ends_with('>') {
        &input[1..input.len()-1]
    } else if input.starts_with('[') && input.ends_with(']') {
        &input[1..input.len()-1]
    } else {
        input
    }
}

/// Calculates the Levenshtein distance between two strings
pub fn levenshtein_distance(s1: &str, s2: &str) -> usize {
    let len1 = s1.chars().count();
    let len2 = s2.chars().count();
    
    if len1 == 0 {
        return len2;
    }
    if len2 == 0 {
        return len1;
    }
    
    let mut matrix = vec![vec![0; len2 + 1]; len1 + 1];
    
    for i in 0..=len1 {
        matrix[i][0] = i;
    }
    
    for j in 0..=len2 {
        matrix[0][j] = j;
    }
    
    let s1_chars: Vec<char> = s1.chars().collect();
    let s2_chars: Vec<char> = s2.chars().collect();
    
    for i in 1..=len1 {
        for j in 1..=len2 {
            let cost = if s1_chars[i - 1] == s2_chars[j - 1] { 0 } else { 1 };
            matrix[i][j] = (matrix[i - 1][j] + 1)
                .min(matrix[i][j - 1] + 1)
                .min(matrix[i - 1][j - 1] + cost);
        }
    }
    
    matrix[len1][len2]
}

/// Finds similar strings based on Levenshtein distance
pub fn find_similar_strings(target: &str, candidates: &[String], max_distance: usize) -> Vec<String> {
    let mut similarities: Vec<(String, usize)> = candidates
        .iter()
        .map(|candidate| {
            let distance = levenshtein_distance(target, candidate);
            (candidate.clone(), distance)
        })
        .filter(|(_, distance)| *distance <= max_distance)
        .collect();
    
    // Sort by distance (closest first)
    similarities.sort_by(|a, b| a.1.cmp(&b.1));
    
    // Return only the strings, not the distances
    similarities.into_iter().map(|(s, _)| s).collect()
}

/// Gets the appropriate exit code for a CLI error, considering custom exit codes
pub fn get_exit_code(error: &CliError, command: &Command) -> i32 {
    // First check if there's a custom exit code for this error type
    let error_type = match error {
        CliError::UnknownOption(_) => "unknown-option",
        CliError::MissingRequiredOption(_) => "missing-required-option",
        CliError::InvalidOptionValue(_, _) => "invalid-option-value",
        CliError::UnknownCommand(_) => "unknown-command",
        CliError::TooManyArguments => "too-many-arguments",
        CliError::NotEnoughArguments => "not-enough-arguments",
        CliError::HelpRequested => "help-requested",
        CliError::VersionRequested => "version-requested",
        CliError::General(_) => "general-error",
        CliError::UnknownOptionWithSuggestions(_, _) => "unknown-option",
        CliError::UnknownCommandWithSuggestions(_, _) => "unknown-command",
    };
    
    // Check for custom exit code
    if let Some(custom_code) = command.get_custom_exit_code(error_type) {
        custom_code
    } else {
        // Use the default exit code
        error.exit_code()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_to_camel_case() {
        assert_eq!(to_camel_case("test-string"), "testString");
        assert_eq!(to_camel_case("test_string"), "testString");
        assert_eq!(to_camel_case("test"), "test");
    }

    #[test]
    fn test_to_kebab_case() {
        assert_eq!(to_kebab_case("testString"), "test-string");
        assert_eq!(to_kebab_case("TestString"), "test-string");
        assert_eq!(to_kebab_case("test"), "test");
    }

    #[test]
    fn test_strip_brackets() {
        assert_eq!(strip_brackets("<test>"), "test");
        assert_eq!(strip_brackets("[test]"), "test");
        assert_eq!(strip_brackets("test"), "test");
    }
    
    #[test]
    fn test_levenshtein_distance() {
        assert_eq!(levenshtein_distance("kitten", "sitting"), 3);
        assert_eq!(levenshtein_distance("hello", "hello"), 0);
        assert_eq!(levenshtein_distance("", "hello"), 5);
        assert_eq!(levenshtein_distance("hello", ""), 5);
    }
    
    #[test]
    fn test_find_similar_strings() {
        let candidates = vec![
            "help".to_string(),
            "hello".to_string(),
            "world".to_string(),
            "test".to_string(),
        ];
        
        let similar = find_similar_strings("helo", &candidates, 2);
        assert!(similar.contains(&"hello".to_string()));
        assert!(similar.contains(&"help".to_string()));
    }
}