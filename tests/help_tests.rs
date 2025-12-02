//! Tests for help system functionality

use myaddon::{Command, CmdOption, Argument, Help};

#[test]
fn test_help_generation() {
    // Create a command with options and arguments
    let mut command = Command::new("test")
        .description("A test command")
        .version("1.0.0");
        
    // Add options
    let verbose_option = CmdOption::new("-v, --verbose")
        .description("Enable verbose output");
    command.add_option(verbose_option);
    
    let file_option = CmdOption::new("-f, --file <path>")
        .description("Input file path")
        .takes_value(true);
    command.add_option(file_option);
    
    // Add arguments
    let input_arg = Argument::new("<input>")
        .description("Input file")
        .required(true);
    command.add_argument(input_arg);
    
    let output_arg = Argument::new("[output]")
        .description("Output file")
        .required(false);
    command.add_argument(output_arg);
    
    // Add subcommands
    let subcmd = Command::new("sub")
        .description("A subcommand")
        .alias("s");
    command.add_command(subcmd);
    
    // Create help generator
    let help = Help::new(command);
    let help_text = help.generate();
    
    // Verify the help text contains expected elements
    assert!(help_text.contains("test - A test command"));
    assert!(help_text.contains("Usage: test [options] <input> [output]"));
    assert!(help_text.contains("Options:"));
    assert!(help_text.contains("-v, --verbose"));
    assert!(help_text.contains("Enable verbose output"));
    assert!(help_text.contains("-f, --file <path>"));
    assert!(help_text.contains("Input file path"));
    assert!(help_text.contains("Arguments:"));
    assert!(help_text.contains("<input>"));
    assert!(help_text.contains("Input file (required)"));
    assert!(help_text.contains("[output]"));
    assert!(help_text.contains("Output file"));
    assert!(help_text.contains("Commands:"));
    assert!(help_text.contains("sub"));
    assert!(help_text.contains("A subcommand"));
    assert!(help_text.contains("aliases: s"));
    assert!(help_text.contains("Version: 1.0.0"));
}