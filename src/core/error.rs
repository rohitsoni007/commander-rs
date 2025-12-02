//! Error handling for the CLI tool

use std::fmt;

/// Represents an error in the CLI tool
#[derive(Debug)]
pub enum CliError {
    /// An unknown option was provided
    UnknownOption(String),
    /// A required option is missing
    MissingRequiredOption(String),
    /// An invalid value was provided for an option
    InvalidOptionValue(String, String),
    /// An unknown command was provided
    UnknownCommand(String),
    /// Too many arguments were provided
    TooManyArguments,
    /// Not enough arguments were provided
    NotEnoughArguments,
    /// Help was requested
    HelpRequested,
    /// Version was requested
    VersionRequested,
    /// A general error with a message
    General(String),
    /// An unknown option was provided with suggestions
    UnknownOptionWithSuggestions(String, Vec<String>),
    /// An unknown command was provided with suggestions
    UnknownCommandWithSuggestions(String, Vec<String>),
}

impl CliError {
    /// Returns the default exit code for this error
    pub fn exit_code(&self) -> i32 {
        match self {
            CliError::UnknownOption(_) => 1,
            CliError::MissingRequiredOption(_) => 1,
            CliError::InvalidOptionValue(_, _) => 1,
            CliError::UnknownCommand(_) => 1,
            CliError::TooManyArguments => 1,
            CliError::NotEnoughArguments => 1,
            CliError::HelpRequested => 0,
            CliError::VersionRequested => 0,
            CliError::General(_) => 1,
            CliError::UnknownOptionWithSuggestions(_, _) => 1,
            CliError::UnknownCommandWithSuggestions(_, _) => 1,
        }
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CliError::UnknownOption(option) => write!(f, "Unknown option: {}", option),
            CliError::MissingRequiredOption(option) => write!(f, "Missing required option: {}", option),
            CliError::InvalidOptionValue(option, value) => write!(f, "Invalid value '{}' for option: {}", value, option),
            CliError::UnknownCommand(command) => write!(f, "Unknown command: {}", command),
            CliError::TooManyArguments => write!(f, "Too many arguments provided"),
            CliError::NotEnoughArguments => write!(f, "Not enough arguments provided"),
            CliError::HelpRequested => write!(f, "Help requested"),
            CliError::VersionRequested => write!(f, "Version requested"),
            CliError::General(message) => write!(f, "{}", message),
            CliError::UnknownOptionWithSuggestions(option, suggestions) => {
                write!(f, "Unknown option: {}\n\nDid you mean one of these?\n", option)?;
                for suggestion in suggestions {
                    writeln!(f, "  {}", suggestion)?;
                }
                Ok(())
            },
            CliError::UnknownCommandWithSuggestions(command, suggestions) => {
                write!(f, "Unknown command: {}\n\nDid you mean one of these?\n", command)?;
                for suggestion in suggestions {
                    writeln!(f, "  {}", suggestion)?;
                }
                Ok(())
            },
        }
    }
}

impl std::error::Error for CliError {}

/// A result type for CLI operations
pub type Result<T> = std::result::Result<T, CliError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exit_codes() {
        // Test default exit codes
        assert_eq!(CliError::UnknownOption("test".to_string()).exit_code(), 1);
        assert_eq!(CliError::MissingRequiredOption("test".to_string()).exit_code(), 1);
        assert_eq!(CliError::InvalidOptionValue("test".to_string(), "value".to_string()).exit_code(), 1);
        assert_eq!(CliError::UnknownCommand("test".to_string()).exit_code(), 1);
        assert_eq!(CliError::TooManyArguments.exit_code(), 1);
        assert_eq!(CliError::NotEnoughArguments.exit_code(), 1);
        assert_eq!(CliError::HelpRequested.exit_code(), 0);
        assert_eq!(CliError::VersionRequested.exit_code(), 0);
        assert_eq!(CliError::General("test".to_string()).exit_code(), 1);
        assert_eq!(CliError::UnknownOptionWithSuggestions("test".to_string(), vec![]).exit_code(), 1);
        assert_eq!(CliError::UnknownCommandWithSuggestions("test".to_string(), vec![]).exit_code(), 1);
    }
}