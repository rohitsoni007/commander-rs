//! Tests for the CLI tool implementation

use myaddon::{Command, CmdOption, Argument};

#[test]
fn test_command_creation() {
    let command = Command::new("test")
        .description("A test command")
        .version("1.0.0");
    
    assert_eq!(command.get_name(), "test");
    assert_eq!(command.get_description(), "A test command");
    assert_eq!(command.get_version(), "1.0.0");
}

#[test]
fn test_option_creation() {
    let option = CmdOption::new("-v, --verbose")
        .description("Enable verbose output")
        .takes_value(false)
        .required(true)
        .default_value("false");
    
    assert_eq!(option.get_flags(), "-v, --verbose");
    assert_eq!(option.get_description(), "Enable verbose output");
    assert_eq!(option.get_default_value(), Some("false"));
    assert!(option.is_required());
    assert!(option.is_boolean());
}

#[test]
fn test_argument_creation() {
    let argument = Argument::new("<file>")
        .description("Input file")
        .required(true)
        .multiple(false)
        .default_value("input.txt");
    
    assert_eq!(argument.get_name(), "<file>");
    assert_eq!(argument.get_description(), "Input file");
    assert_eq!(argument.get_default_value(), Some("input.txt"));
    assert!(argument.is_required());
    assert!(!argument.is_multiple());
}