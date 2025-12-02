//! Tests for executable subcommand argument forwarding

use myaddon::{Command, Parser};

#[test]
fn test_executable_forwarding() {
    // Create main command
    let mut program = Command::new("mycli")
        .description("A CLI tool")
        .version("1.0.0");

    // Add executable subcommand
    let install_cmd = Command::new("install")
        .description("Install packages")
        .executable("./bin/install");
        
    program.add_command(install_cmd);

    // Test parsing with executable subcommand and arguments
    let args = vec![
        "program".to_string(),
        "install".to_string(),
        "package1".to_string(),
        "package2".to_string(),
        "--verbose".to_string(),
    ];
    
    let parser = Parser::new(args).command(program);
    let result = parser.parse().expect("Parsing failed");
    
    let commands = result.get_commands();
    let arguments = result.get_arguments();
    let options = result.get_options();
    
    // Verify command parsing
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0], "install");
    
    // Verify argument forwarding to executable
    assert_eq!(arguments.len(), 3);
    assert_eq!(arguments[0], "package1");
    assert_eq!(arguments[1], "package2");
    assert_eq!(arguments[2], "--verbose");
    
    // No options should be parsed since they're forwarded to the executable
    assert_eq!(options.len(), 0);
}

#[test]
fn test_executable_forwarding_with_alias() {
    // Create main command
    let mut program = Command::new("mycli")
        .description("A CLI tool")
        .version("1.0.0");

    // Add executable subcommand with alias
    let remove_cmd = Command::new("remove")
        .description("Remove packages")
        .alias("rm")
        .executable("./bin/remove");
        
    program.add_command(remove_cmd);

    // Test parsing with executable subcommand alias and arguments
    let args = vec![
        "program".to_string(),
        "rm".to_string(),
        "package1".to_string(),
        "-f".to_string(),
    ];
    
    let parser = Parser::new(args).command(program);
    let result = parser.parse().expect("Parsing failed");
    
    let commands = result.get_commands();
    let arguments = result.get_arguments();
    let options = result.get_options();
    
    // Verify command parsing with alias
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0], "rm");
    
    // Verify argument forwarding to executable
    assert_eq!(arguments.len(), 2);
    assert_eq!(arguments[0], "package1");
    assert_eq!(arguments[1], "-f");
    
    // No options should be parsed since they're forwarded to the executable
    assert_eq!(options.len(), 0);
}