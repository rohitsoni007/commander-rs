//! Help system implementation for the CLI tool

use crate::core::command::Command;
use crate::core::utils::strip_brackets;
use std::collections::HashMap;

/// Generates help text for commands
pub struct Help {
    /// The command to generate help for
    command: Command,
    /// Whether to position help before or after the command usage
    help_position: HelpPosition,
}

/// Position of help text relative to command usage
#[derive(Clone, Copy, PartialEq)]
pub enum HelpPosition {
    /// Help text appears before command usage
    Before,
    /// Help text appears after command usage
    After,
}

impl Help {
    /// Creates a new help generator
    pub fn new(command: Command) -> Self {
        Help {
            command,
            help_position: HelpPosition::Before, // Default to before positioning
        }
    }
    
    /// Sets the help position
    pub fn help_position(mut self, position: HelpPosition) -> Self {
        self.help_position = position;
        self
    }

    /// Formats an option for display in help text
    fn format_option(&self, option: &crate::core::option::CmdOption) -> String {
        let mut formatted = option.get_flags().to_string();
        
        // If the option takes a value and has a value name, use it
        if option.does_take_value() {
            if let Some(value_name) = option.get_value_name() {
                // For variadic options, show ellipsis
                if option.is_variadic() {
                    formatted.push_str(&format!(" <{}...>", value_name));
                } else if option.has_optional_value() {
                    // For optional values, show square brackets
                    formatted.push_str(&format!(" [{}]", value_name));
                } else {
                    // Append the value name to the flags
                    formatted.push_str(&format!(" <{}>", value_name));
                }
            } else {
                // If no value name is set, try to extract one from the flags
                // Look for patterns like "--input <file>" in the flags
                let flags = option.get_flags();
                if let Some(start) = flags.find('<') {
                    if let Some(end) = flags.find('>') {
                        if end > start {
                            // Already has a value name in the flags, keep as is
                            return formatted;
                        }
                    }
                }
                // For variadic options, show ellipsis
                if option.is_variadic() {
                    formatted.push_str(" <value...>");
                } else if option.has_optional_value() {
                    // For optional values, show square brackets
                    formatted.push_str(" [value]");
                } else {
                    // If no value name in flags, add a generic one
                    formatted.push_str(" <value>");
                }
            }
        }
        
        formatted
    }

    /// Generates the help text
    pub fn generate(&self) -> String {
        let mut help_text = String::new();
        
        if self.help_position == HelpPosition::Before {
            // Add command name and description
            help_text.push_str(&format!("{} - {}\n", self.command.get_name(), self.command.get_description()));
            
            // Add usage information
            help_text.push_str(&format!("Usage: {} [options]", self.command.get_name()));
            
            // Add arguments to usage
            for arg in self.command.get_arguments() {
                if arg.is_required() {
                    help_text.push_str(&format!(" <{}>", strip_brackets(arg.get_name())));
                } else {
                    help_text.push_str(&format!(" [{}]", strip_brackets(arg.get_name())));
                }
            }
            
            help_text.push_str("\n\n");
        }
        
        // Group options by their group/category
        let mut grouped_options: HashMap<Option<String>, Vec<&crate::core::option::CmdOption>> = HashMap::new();
        
        // Add all options to their respective groups
        for option in self.command.get_options() {
            let group = option.get_group().map(|s| s.to_string());
            grouped_options.entry(group).or_insert_with(Vec::new).push(option);
        }
        
        // Add options section, organized by groups
        if !self.command.get_options().is_empty() {
            // Get all unique groups and sort them
            let mut groups: Vec<Option<String>> = grouped_options.keys().cloned().collect();
            groups.sort_by(|a, b| {
                match (a, b) {
                    (None, None) => std::cmp::Ordering::Equal,
                    (None, Some(_)) => std::cmp::Ordering::Less,
                    (Some(_), None) => std::cmp::Ordering::Greater,
                    (Some(a), Some(b)) => a.cmp(b),
                }
            });
            
            for group in groups {
                let options = grouped_options.get(&group).unwrap();
                
                if let Some(group_name) = &group {
                    help_text.push_str(&format!("{}:\n", group_name));
                } else {
                    help_text.push_str("Options:\n");
                }
                
                for option in options {
                    let formatted_option = self.format_option(option);
                    let mut description = option.get_description().to_string();
                    
                    // Add note about negatable options
                    if option.is_negatable() && option.is_boolean() {
                        description.push_str(" (can be negated with --no-)");
                    }
                    
                    // Add note about custom processors
                    if option.uses_custom_processor() {
                        description.push_str(" (custom processor)");
                    }
                    
                    // Add note about choice constraints
                    if let Some(choices) = option.get_choices() {
                        description.push_str(&format!(" [choices: {}]", choices.join(", ")));
                    }
                    
                    // Add note about environment variable fallbacks
                    if let Some(env_var) = option.get_env_var() {
                        description.push_str(&format!(" [env: {}]", env_var));
                    }
                    
                    help_text.push_str(&format!("  {}\t{}\n", formatted_option, description));
                }
                help_text.push_str("\n");
            }
        }
        
        // Group arguments by their group/category
        let mut grouped_arguments: HashMap<Option<String>, Vec<&crate::core::argument::Argument>> = HashMap::new();
        
        // Add all arguments to their respective groups
        for arg in self.command.get_arguments() {
            let group = arg.get_group().map(|s| s.to_string());
            grouped_arguments.entry(group).or_insert_with(Vec::new).push(arg);
        }
        
        // Add arguments section, organized by groups
        if !self.command.get_arguments().is_empty() {
            // Get all unique groups and sort them
            let mut groups: Vec<Option<String>> = grouped_arguments.keys().cloned().collect();
            groups.sort_by(|a, b| {
                match (a, b) {
                    (None, None) => std::cmp::Ordering::Equal,
                    (None, Some(_)) => std::cmp::Ordering::Less,
                    (Some(_), None) => std::cmp::Ordering::Greater,
                    (Some(a), Some(b)) => a.cmp(b),
                }
            });
            
            for group in groups {
                let args = grouped_arguments.get(&group).unwrap();
                
                if let Some(group_name) = &group {
                    help_text.push_str(&format!("{}:\n", group_name));
                } else {
                    help_text.push_str("Arguments:\n");
                }
                
                for arg in args {
                    let mut arg_name = arg.get_name().to_string();
                    let required = if arg.is_required() { " (required)" } else { "" };
                    
                    // Add note about variadic arguments
                    if arg.is_multiple() {
                        arg_name.push_str(" (variadic)");
                    }
                    
                    // Add note about custom processors
                    if arg.uses_custom_processor() {
                        arg_name.push_str(" (custom processor)");
                    }
                    
                    // Add note about choice constraints
                    if let Some(choices) = arg.get_choices() {
                        arg_name.push_str(&format!(" [choices: {}]", choices.join(", ")));
                    }
                    
                    help_text.push_str(&format!("  {}\t{}{}\n", arg_name, arg.get_description(), required));
                }
                help_text.push_str("\n");
            }
        }
        
        // Add subcommands section
        if !self.command.get_subcommands().is_empty() {
            help_text.push_str("Commands:\n");
            for subcmd in self.command.get_subcommands() {
                help_text.push_str(&format!("  {}\t{}\n", subcmd.get_name(), subcmd.get_description()));
                if let Some(alias) = subcmd.get_alias() {
                    help_text.push_str(&format!("    aliases: {}\n", alias));
                }
            }
            help_text.push_str("\n");
        }
        
        if self.help_position == HelpPosition::After {
            // Add command name and description
            help_text.push_str(&format!("{} - {}\n", self.command.get_name(), self.command.get_description()));
            
            // Add usage information
            help_text.push_str(&format!("Usage: {} [options]", self.command.get_name()));
            
            // Add arguments to usage
            for arg in self.command.get_arguments() {
                if arg.is_required() {
                    help_text.push_str(&format!(" <{}>", strip_brackets(arg.get_name())));
                } else {
                    help_text.push_str(&format!(" [{}]", strip_brackets(arg.get_name())));
                }
            }
            
            help_text.push_str("\n\n");
        }
        
        // Add version information
        if !self.command.get_version().is_empty() {
            help_text.push_str(&format!("Version: {}\n", self.command.get_version()));
        }
        
        help_text
    }
    
    /// Prints the help text to stdout
    pub fn print(&self) {
        println!("{}", self.generate());
    }
}