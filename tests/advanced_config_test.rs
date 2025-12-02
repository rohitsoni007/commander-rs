#[cfg(test)]
mod tests {
    use myaddon::{Command, Parser, Argument};

    #[test]
    fn test_enable_positional_options() {
        let cmd = Command::new("test")
            .enable_positional_options(true);
        
        assert!(cmd.are_positional_options_enabled());
    }

    #[test]
    fn test_enable_pass_through_options() {
        let cmd = Command::new("test")
            .enable_pass_through_options(true);
        
        assert!(cmd.are_pass_through_options_enabled());
    }

    #[test]
    fn test_enable_unknown_options() {
        let cmd = Command::new("test")
            .enable_unknown_options(true);
        
        assert!(cmd.are_unknown_options_enabled());
    }

    #[test]
    fn test_enable_excess_arguments() {
        let cmd = Command::new("test")
            .enable_excess_arguments(false);
        
        assert!(!cmd.are_excess_arguments_enabled());
    }

    #[test]
    fn test_custom_output_handler() {
        let cmd = Command::new("test")
            .set_output_handler(|message| {
                println!("Output: {}", message);
            });
        
        assert!(cmd.get_output_handler().is_some());
    }

    #[test]
    fn test_custom_exit_handler() {
        let cmd = Command::new("test")
            .set_exit_handler(|code| {
                println!("Exit code: {}", code);
            });
        
        assert!(cmd.get_exit_handler().is_some());
    }

    #[test]
    fn test_parser_with_pass_through() {
        let program = Command::new("test")
            .enable_pass_through_options(true)
            .enable_unknown_options(true); // Also enable unknown options
        
        let mut program = program; // Make it mutable
        program.add_argument(Argument::new("file").required(true));

        let args = vec!["test".to_string(), "README.md".to_string(), "--unknown".to_string(), "value".to_string()];
        let parser = Parser::new(args).command(program);
        
        let result = parser.parse();
        // Print the error for debugging
        if let Err(e) = &result {
            println!("Parse error: {}", e);
        }
        assert!(result.is_ok());
        
        let result = result.unwrap();
        assert_eq!(result.get_arguments().len(), 1);
        assert_eq!(result.get_arguments()[0], "README.md");
    }
}