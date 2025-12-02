//! Tests for subcommand functionality

use myaddon::{Command, Parser};

#[test]
fn test_subcommand_parsing() {
    // Create main command
    let mut main_cmd = Command::new("mycli")
        .description("A CLI tool")
        .version("1.0.0");
    
    // Create subcommands
    let install_cmd = Command::new("install")
        .description("Install packages");
        
    let remove_cmd = Command::new("remove")
        .description("Remove packages")
        .alias("rm");
    
    // Add subcommands to main command
    main_cmd.add_command(install_cmd);
    main_cmd.add_command(remove_cmd);
    
    // Test parsing with subcommand
    let args = vec![
        "program".to_string(),
        "install".to_string(),
    ];
    
    let parser = Parser::new(args).command(main_cmd);
    let result = parser.parse().expect("Parsing failed");
    
    let commands = result.get_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0], "install");
}

#[test]
fn test_subcommand_with_alias() {
    // Create main command
    let mut main_cmd = Command::new("mycli")
        .description("A CLI tool")
        .version("1.0.0");
    
    // Create subcommand with alias
    let remove_cmd = Command::new("remove")
        .description("Remove packages")
        .alias("rm");
    
    // Add subcommand to main command
    main_cmd.add_command(remove_cmd);
    
    // Test parsing with alias
    let args = vec![
        "program".to_string(),
        "rm".to_string(),
    ];
    
    let parser = Parser::new(args).command(main_cmd);
    let result = parser.parse().expect("Parsing failed");
    
    let commands = result.get_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0], "rm");
}