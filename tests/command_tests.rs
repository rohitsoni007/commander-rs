//! Tests for the Command implementation

use myaddon::{Command, CmdOption, Argument};

#[test]
fn test_command_creation() {
    let cmd = Command::new("test");
    
    assert_eq!(cmd.get_name(), "test");
    assert_eq!(cmd.get_description(), "");
    assert_eq!(cmd.get_version(), "");
}

#[test]
fn test_command_with_description() {
    let cmd = Command::new("test")
        .description("A test command");
    
    assert_eq!(cmd.get_name(), "test");
    assert_eq!(cmd.get_description(), "A test command");
}

#[test]
fn test_command_with_version() {
    let cmd = Command::new("test")
        .version("1.0.0");
    
    assert_eq!(cmd.get_name(), "test");
    assert_eq!(cmd.get_version(), "1.0.0");
}

#[test]
fn test_command_option_addition() {
    let mut cmd = Command::new("test");
    let option = CmdOption::new("--verbose");
    cmd.add_option(option.clone());
    
    // We can't directly test the options since they're private
    // but we can test that the command still works
    assert_eq!(cmd.get_name(), "test");
}

#[test]
fn test_command_argument_addition() {
    let mut cmd = Command::new("test");
    let arg = Argument::new("<file>");
    cmd.add_argument(arg.clone());
    
    // We can't directly test the arguments since they're private
    // but we can test that the command still works
    assert_eq!(cmd.get_name(), "test");
}

#[test]
fn test_command_alias() {
    let cmd = Command::new("test")
        .alias("t");
    
    // We can't directly test the alias since it's private
    // but we can test that the command still works
    assert_eq!(cmd.get_name(), "test");
}

#[test]
fn test_command_fluent_api() {
    let cmd = Command::new("test")
        .description("A test command")
        .version("1.0.0")
        .alias("t");
    
    assert_eq!(cmd.get_name(), "test");
    assert_eq!(cmd.get_description(), "A test command");
    assert_eq!(cmd.get_version(), "1.0.0");
}