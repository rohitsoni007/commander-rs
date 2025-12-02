//! Tests for option value parsing

use myaddon::{Parser, Command, CmdOption};

#[test]
fn test_option_with_value() {
    // Create command with options
    let mut cmd = Command::new("test");
    let output_option = CmdOption::new("--output")
        .takes_value(true);
    cmd.add_option(output_option);
    
    let args = vec![
        "program".to_string(),
        "--output".to_string(),
        "file.txt".to_string(),
    ];
    
    let parser = Parser::new(args).command(cmd);
    let result = parser.parse().expect("Parsing failed");
    
    let arguments = result.get_arguments();
    let options = result.get_options();
    
    assert_eq!(arguments.len(), 0);  // No separate arguments, just option value
    
    assert_eq!(options.len(), 1);
    assert!(options.contains_key("--output"));
    assert_eq!(options.get("--output").unwrap(), "file.txt");
}

#[test]
fn test_multiple_options_with_values() {
    // Create command with options
    let mut cmd = Command::new("test");
    let input_option = CmdOption::new("--input")
        .takes_value(true);
    cmd.add_option(input_option);
    
    let output_option = CmdOption::new("--output")
        .takes_value(true);
    cmd.add_option(output_option);
    
    let verbose_option = CmdOption::new("--verbose");
    cmd.add_option(verbose_option);
    
    let args = vec![
        "program".to_string(),
        "--input".to_string(),
        "input.txt".to_string(),
        "--output".to_string(),
        "output.txt".to_string(),
        "--verbose".to_string(),
    ];
    
    let parser = Parser::new(args).command(cmd);
    let result = parser.parse().expect("Parsing failed");
    
    let arguments = result.get_arguments();
    let options = result.get_options();
    
    assert_eq!(arguments.len(), 0);  // No separate arguments, just option values
    
    assert_eq!(options.len(), 3);
    assert!(options.contains_key("--input"));
    assert_eq!(options.get("--input").unwrap(), "input.txt");
    assert!(options.contains_key("--output"));
    assert_eq!(options.get("--output").unwrap(), "output.txt");
    assert!(options.contains_key("--verbose"));
}

#[test]
fn test_mixed_args_and_options() {
    // Create command with options
    let mut cmd = Command::new("test");
    let flag_option = CmdOption::new("--flag")
        .takes_value(true);
    cmd.add_option(flag_option);
    
    let option_option = CmdOption::new("--option")
        .takes_value(true);
    cmd.add_option(option_option);
    
    let args = vec![
        "program".to_string(),
        "arg1".to_string(),
        "--flag".to_string(),
        "value1".to_string(),
        "arg2".to_string(),
        "--option".to_string(),
        "value2".to_string(),
    ];
    
    let parser = Parser::new(args).command(cmd);
    let result = parser.parse().expect("Parsing failed");
    
    let arguments = result.get_arguments();
    let options = result.get_options();
    
    assert_eq!(arguments.len(), 2);  // Only actual arguments, not option values
    assert_eq!(arguments[0], "arg1");
    assert_eq!(arguments[1], "arg2");
    
    assert_eq!(options.len(), 2);
    assert!(options.contains_key("--flag"));
    assert_eq!(options.get("--flag").unwrap(), "value1");
    assert!(options.contains_key("--option"));
    assert_eq!(options.get("--option").unwrap(), "value2");
}

#[test]
fn test_option_value_name() {
    // Test that value_name method works correctly
    let option = CmdOption::new("--output")
        .takes_value(true)
        .value_name("file");
    
    assert_eq!(option.get_value_name(), Some("file"));
    
    // Test that it works with default_value as well
    let option_with_default = CmdOption::new("--output")
        .takes_value(true)
        .value_name("file")
        .default_value("output.txt");
    
    assert_eq!(option_with_default.get_value_name(), Some("file"));
    assert_eq!(option_with_default.get_default_value(), Some("output.txt"));
}

#[test]
fn test_option_default_value() {
    // Test that default_value method works correctly
    let option = CmdOption::new("--output")
        .takes_value(true)
        .default_value("output.txt");
    
    assert_eq!(option.get_default_value(), Some("output.txt"));
    
    // Test that it works with value_name as well
    let option_with_value_name = CmdOption::new("--output")
        .takes_value(true)
        .default_value("output.txt")
        .value_name("file");
    
    assert_eq!(option_with_value_name.get_default_value(), Some("output.txt"));
    assert_eq!(option_with_value_name.get_value_name(), Some("file"));
}