//! Tests for the parser implementation

use myaddon::{Parser, Command, CmdOption};

#[test]
fn test_simple_parsing() {
    // Create command with options
    let mut cmd = Command::new("test");
    let option_option = CmdOption::new("--option");
    cmd.add_option(option_option);
    
    let args = vec![
        "program".to_string(),
        "arg1".to_string(),
        "--option".to_string(),
        "arg2".to_string(),
    ];
    
    let parser = Parser::new(args).command(cmd);
    let result = parser.parse().expect("Parsing failed");
    
    let arguments = result.get_arguments();
    let options = result.get_options();
    
    assert_eq!(arguments.len(), 2);
    assert_eq!(arguments[0], "arg1");
    assert_eq!(arguments[1], "arg2");
    
    assert_eq!(options.len(), 1);
    assert!(options.contains_key("--option"));
}

#[test]
fn test_option_parsing() {
    // Create command with options
    let mut cmd = Command::new("test");
    let verbose_option = CmdOption::new("--verbose");
    cmd.add_option(verbose_option);
    
    let v_option = CmdOption::new("-v");
    cmd.add_option(v_option);
    
    let args = vec![
        "program".to_string(),
        "--verbose".to_string(),
        "-v".to_string(),
    ];
    
    let parser = Parser::new(args).command(cmd);
    let result = parser.parse().expect("Parsing failed");
    
    let options = result.get_options();
    
    assert_eq!(options.len(), 2);
    assert!(options.contains_key("--verbose"));
    assert!(options.contains_key("-v"));
}

#[test]
fn test_mixed_parsing() {
    // Create command with options
    let mut cmd = Command::new("test");
    let verbose_option = CmdOption::new("--verbose");
    cmd.add_option(verbose_option);
    
    let f_option = CmdOption::new("-f");
    cmd.add_option(f_option);
    
    let args = vec![
        "program".to_string(),
        "input.txt".to_string(),
        "--verbose".to_string(),
        "output.txt".to_string(),
        "-f".to_string(),
    ];
    
    let parser = Parser::new(args).command(cmd);
    let result = parser.parse().expect("Parsing failed");
    
    let arguments = result.get_arguments();
    let options = result.get_options();
    
    assert_eq!(arguments.len(), 2);
    assert_eq!(arguments[0], "input.txt");
    assert_eq!(arguments[1], "output.txt");
    
    assert_eq!(options.len(), 2);
    assert!(options.contains_key("--verbose"));
    assert!(options.contains_key("-f"));
}