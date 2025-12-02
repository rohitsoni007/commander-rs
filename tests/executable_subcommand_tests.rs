//! Tests for executable subcommand functionality

use myaddon::Command;

#[test]
fn test_executable_subcommand() {
    // Create an executable subcommand
    let executable_cmd = Command::new("install")
        .description("Install packages")
        .executable("./install.sh");
        
    // Verify the command is marked as executable
    assert!(executable_cmd.is_executable());
    assert_eq!(executable_cmd.get_executable_path(), Some("./install.sh"));
    assert_eq!(executable_cmd.get_name(), "install");
    assert_eq!(executable_cmd.get_description(), "Install packages");
}

#[test]
fn test_non_executable_command() {
    // Create a regular command
    let regular_cmd = Command::new("list")
        .description("List packages");
        
    // Verify the command is not marked as executable
    assert!(!regular_cmd.is_executable());
    assert_eq!(regular_cmd.get_executable_path(), None);
    assert_eq!(regular_cmd.get_name(), "list");
    assert_eq!(regular_cmd.get_description(), "List packages");
}