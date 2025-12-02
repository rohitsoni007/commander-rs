//! Parser implementation for the CLI tool

use crate::core::command::{Command, JsCommand};
use crate::core::option::CmdOption;
use crate::core::error::CliError;
use crate::core::utils::find_similar_strings;
use std::collections::HashMap;
use napi_derive::napi;

/// Represents the result of parsing command line arguments (JavaScript-friendly version)
#[napi]
pub struct JsParseResult {
    /// The matched commands
    pub commands: Vec<String>,
    /// The parsed arguments
    pub arguments: Vec<String>,
    /// The parsed options (as a JSON string to avoid HashMap issues)
    pub options_json: String,
    /// Pass-through arguments (when pass-through is enabled)
    pub pass_through_args: Vec<String>,
}

/// Represents the result of parsing command line arguments
pub struct ParseResult {
    /// The matched commands
    commands: Vec<String>,
    /// The parsed arguments
    arguments: Vec<String>,
    /// The parsed options
    options: HashMap<String, String>,
    /// Pass-through arguments (when pass-through is enabled)
    pass_through_args: Vec<String>,
}

impl ParseResult {
    /// Creates a new parse result
    pub fn new(commands: Vec<String>, arguments: Vec<String>, options: HashMap<String, String>) -> Self {
        ParseResult {
            commands,
            arguments,
            options,
            pass_through_args: Vec::new(),
        }
    }

    /// Creates a new parse result with pass-through arguments
    pub fn new_with_pass_through(
        commands: Vec<String>,
        arguments: Vec<String>,
        options: HashMap<String, String>,
        pass_through_args: Vec<String>,
    ) -> Self {
        ParseResult {
            commands,
            arguments,
            options,
            pass_through_args,
        }
    }

    /// Gets the matched commands
    pub fn get_commands(&self) -> &[String] {
        &self.commands
    }

    /// Gets the parsed arguments
    pub fn get_arguments(&self) -> &[String] {
        &self.arguments
    }

    /// Gets the parsed options
    pub fn get_options(&self) -> &HashMap<String, String> {
        &self.options
    }

    /// Gets the pass-through arguments
    pub fn get_pass_through_args(&self) -> &[String] {
        &self.pass_through_args
    }
    
    /// Converts the internal ParseResult to a JsParseResult for NAPI exposure
    pub fn to_js_parse_result(&self) -> JsParseResult {
        // Convert HashMap to JSON string for JavaScript compatibility
        let options_json = serde_json::to_string(&self.options).unwrap_or_else(|_| "{}".to_string());
        
        JsParseResult {
            commands: self.commands.clone(),
            arguments: self.arguments.clone(),
            options_json,
            pass_through_args: self.pass_through_args.clone(),
        }
    }
}

/// Parses command line arguments (JavaScript-friendly version)
#[napi]
pub struct JsParser {
    /// The command line arguments
    args: Vec<String>,
    /// The root command
    root_command: Option<JsCommand>,
}

#[napi]
impl JsParser {
    /// Creates a new JsParser with the given arguments
    #[napi(constructor)]
    pub fn new(args: Vec<String>) -> Self {
        JsParser {
            args,
            root_command: None,
        }
    }

    /// Sets the root command for parsing
    #[napi]
    pub fn command(&mut self, command: &JsCommand) {
        self.root_command = Some(command.clone());
    }

    /// Parses the command line arguments
    #[napi]
    pub fn parse(&self) -> napi::Result<JsParseResult> {
        // Convert JsCommand back to Command for parsing if available
        let root_command = match &self.root_command {
            Some(js_cmd) => {
                let mut cmd = Command::new(&js_cmd.name)
                    .description(&js_cmd.description)
                    .version(&js_cmd.version);
                
                // Set optional fields
                if js_cmd.is_default {
                    cmd = cmd.default(true);
                }
                
                if let Some(ref alias) = js_cmd.alias {
                    cmd = cmd.alias(alias);
                }
                
                if js_cmd.is_executable {
                    if let Some(ref path) = js_cmd.executable_path {
                        cmd = cmd.executable(path);
                    }
                }
                
                cmd = cmd.help_commands(js_cmd.help_commands.iter().map(|s| s.as_str()).collect());
                cmd = cmd.enable_positional_options(js_cmd.enable_positional_options);
                cmd = cmd.enable_pass_through_options(js_cmd.enable_pass_through_options);
                cmd = cmd.enable_unknown_options(js_cmd.enable_unknown_options);
                cmd = cmd.enable_excess_arguments(js_cmd.enable_excess_arguments);
                cmd
            },
            None => Command::new(""),
        };
        
        // Create internal parser
        let parser = Parser::new(self.args.clone()).command(root_command);
        
        // Parse and convert result
        match parser.parse() {
            Ok(result) => Ok(result.to_js_parse_result()),
            Err(CliError::HelpRequested) => {
                // For JavaScript usage, we'll return a special result indicating help was requested
                let mut options = std::collections::HashMap::new();
                options.insert("helpRequested".to_string(), "true".to_string());
                Ok(JsParseResult {
                    commands: vec![],
                    arguments: vec![],
                    options_json: serde_json::to_string(&options).unwrap_or_else(|_| "{}".to_string()),
                    pass_through_args: vec![],
                })
            },
            Err(CliError::VersionRequested) => {
                // For JavaScript usage, we'll return a special result indicating version was requested
                let mut options = std::collections::HashMap::new();
                options.insert("versionRequested".to_string(), "true".to_string());
                Ok(JsParseResult {
                    commands: vec![],
                    arguments: vec![],
                    options_json: serde_json::to_string(&options).unwrap_or_else(|_| "{}".to_string()),
                    pass_through_args: vec![],
                })
            },
            Err(e) => {
                // Convert error to a format that can be handled in JavaScript
                let mut options = std::collections::HashMap::new();
                options.insert("error".to_string(), e.to_string());
                Ok(JsParseResult {
                    commands: vec![],
                    arguments: vec![],
                    options_json: serde_json::to_string(&options).unwrap_or_else(|_| "{}".to_string()),
                    pass_through_args: vec![],
                })
            }
        }
    }
}

/// Parses command line arguments
pub struct Parser {
    /// The command line arguments
    args: Vec<String>,
    /// The root command
    root_command: Command,
}

impl Parser {
    /// Creates a new parser with the given arguments
    pub fn new(args: Vec<String>) -> Self {
        // Skip the first argument (program name)
        let args = args.into_iter().skip(1).collect();
        Parser {
            args,
            root_command: Command::new(""),
        }
    }

    /// Sets the root command for parsing
    pub fn command(mut self, command: Command) -> Self {
        self.root_command = command;
        self
    }

    /// Gets the root command
    pub fn get_root_command(&self) -> &Command {
        &self.root_command
    }

    /// Parses the command line arguments
    pub fn parse(self) -> Result<ParseResult, CliError> {
        let mut commands = Vec::new();
        let mut arguments = Vec::new();
        let mut options = HashMap::new();
        let mut pass_through_args = Vec::new();
        
        let mut i = 0;
        let mut current_command = &self.root_command;
        
        // Check if help is requested before processing other arguments
        if self.is_help_requested(current_command) {
            return Err(CliError::HelpRequested);
        }
        
        // Check if version is requested before processing other arguments
        if self.is_version_requested(current_command) {
            return Err(CliError::VersionRequested);
        }
        
        // Check if pass-through is enabled
        let pass_through_enabled = current_command.are_pass_through_options_enabled();
        let mut in_pass_through_mode = false;
        
        // Process each argument
        while i < self.args.len() {
            let arg = &self.args[i];
            
            // Handle pass-through mode
            if pass_through_enabled && arg == "--" {
                in_pass_through_mode = true;
                i += 1;
                continue;
            }
            
            if in_pass_through_mode {
                // In pass-through mode, collect all remaining arguments
                pass_through_args.push(arg.clone());
                i += 1;
                continue;
            }
            
            // Check if it's an option
            if arg.starts_with('-') {
                // Handle options
                if let Some(option) = self.find_option(current_command, arg) {
                    // If the option takes a value
                    if option.does_take_value() {
                        // Check if it's a variadic option
                        if option.is_variadic() {
                            // For variadic options, collect all subsequent non-option arguments
                            let mut values = Vec::new();
                            i += 1;
                            
                            while i < self.args.len() && !self.should_stop_collecting_values(&self.args[i], current_command) {
                                let value = self.args[i].clone();
                                
                                // Validate choice constraints if present
                                if let Some(choices) = option.get_choices() {
                                    if !choices.contains(&value) {
                                        return Err(CliError::InvalidOptionValue(arg.clone(), value));
                                    }
                                }
                                
                                values.push(value);
                                i += 1;
                            }
                            
                            // Move back one position since the loop went one step too far
                            if i < self.args.len() && self.should_stop_collecting_values(&self.args[i], current_command) {
                                i -= 1;
                            }
                            
                            // Store the values as a comma-separated string
                            options.insert(arg.clone(), values.join(","));
                        } else if option.has_optional_value() {
                            // For optional values, check if the next argument looks like a value
                            let next_arg_available = i + 1 < self.args.len();
                            let next_arg_is_value = next_arg_available && !self.is_option_like(&self.args[i + 1], current_command);
                            
                            if next_arg_is_value {
                                // Use the next argument as the value
                                i += 1;
                                if i < self.args.len() {
                                    let value = self.args[i].clone();
                                    
                                    // Validate choice constraints if present
                                    if let Some(choices) = option.get_choices() {
                                        if !choices.contains(&value) {
                                            return Err(CliError::InvalidOptionValue(arg.clone(), value));
                                        }
                                    }
                                    
                                    options.insert(arg.clone(), value);
                                }
                            } else {
                                // No value provided, insert empty string
                                options.insert(arg.clone(), String::new());
                            }
                        } else {
                            // Required value
                            i += 1;
                            if i < self.args.len() {
                                let value = self.args[i].clone();
                                
                                // Validate choice constraints if present
                                if let Some(choices) = option.get_choices() {
                                    if !choices.contains(&value) {
                                        return Err(CliError::InvalidOptionValue(arg.clone(), value));
                                    }
                                }
                                
                                options.insert(arg.clone(), value);
                            } else {
                                return Err(CliError::InvalidOptionValue(arg.clone(), "Missing value".to_string()));
                            }
                        }
                    } else {
                        // Boolean option (doesn't take a value)
                        options.insert(arg.clone(), String::new());
                        i += 1;
                    }
                    
                    // Check for negatable options
                    if option.is_negatable() && arg.starts_with("--no-") {
                        options.insert(arg.clone(), String::new());
                        i += 1;
                    }
                } else if current_command.are_unknown_options_enabled() {
                    // If unknown options are enabled, treat them as boolean options
                    options.insert(arg.clone(), String::new());
                    i += 1;
                } else {
                    // Unknown option and strict mode
                    let similar_options = self.find_similar_options(current_command, arg);
                    if similar_options.is_empty() {
                        return Err(CliError::UnknownOption(arg.clone()));
                    } else {
                        return Err(CliError::UnknownOptionWithSuggestions(arg.clone(), similar_options));
                    }
                }
            } else {
                // Handle arguments and subcommands
                if let Some(subcommand) = current_command.find_subcommand(arg) {
                    // Found a subcommand
                    commands.push(arg.clone());
                    current_command = subcommand;
                    i += 1;
                } else {
                    // Treat as an argument
                    arguments.push(arg.clone());
                    i += 1;
                }
            }
        }
        
        // Validate required options
        self.validate_required_options(current_command, &options)?;
        
        // Validate required arguments
        self.validate_required_arguments(current_command, &arguments)?;
        
        // If we have a default subcommand and no subcommands were specified, use the default
        if commands.is_empty() {
            if let Some(default_cmd) = current_command.find_default_subcommand() {
                commands.push(default_cmd.get_name().to_string());
            }
        }
        
        Ok(ParseResult::new_with_pass_through(commands, arguments, options, pass_through_args))
    }
    
    /// Checks if help is requested
    fn is_help_requested(&self, command: &Command) -> bool {
        self.args.iter().any(|arg| command.get_help_commands().contains(arg))
    }
    
    /// Checks if version is requested
    fn is_version_requested(&self, _command: &Command) -> bool {
        self.args.iter().any(|arg| arg == "--version" || arg == "-V")
    }
    
    /// Finds an option by flag
    fn find_option<'a>(&self, command: &'a Command, flag: &str) -> Option<&'a CmdOption> {
        command.get_options().iter().find(|opt| {
            opt.get_flags().split(',').any(|f| f.trim() == flag)
        })
    }
    
    /// Checks if an argument looks like an option
    fn is_option_like(&self, arg: &str, command: &Command) -> bool {
        arg.starts_with('-') || command.get_options().iter().any(|opt| {
            opt.get_flags().split(',').any(|f| f.trim() == arg)
        })
    }
    
    /// Determines when to stop collecting values for a variadic option
    fn should_stop_collecting_values(&self, arg: &str, command: &Command) -> bool {
        self.is_option_like(arg, command) || command.find_subcommand(arg).is_some()
    }
    
    /// Finds similar options for error suggestions
    fn find_similar_options(&self, command: &Command, flag: &str) -> Vec<String> {
        let mut all_flags = Vec::new();
        for option in command.get_options() {
            for f in option.get_flags().split(',') {
                all_flags.push(f.trim().to_string());
            }
        }
        find_similar_strings(flag, &all_flags, 2) // Max distance of 2
    }
    
    /// Validates that all required options are present
    fn validate_required_options(&self, command: &Command, options: &HashMap<String, String>) -> Result<(), CliError> {
        for option in command.get_options() {
            if option.is_required() {
                let found = option.get_flags().split(',').any(|flag| {
                    let trimmed_flag = flag.trim();
                    options.contains_key(trimmed_flag) && 
                    (!option.does_take_value() || !options.get(trimmed_flag).unwrap().is_empty())
                });
                
                if !found {
                    return Err(CliError::MissingRequiredOption(option.get_flags().to_string()));
                }
            }
        }
        Ok(())
    }
    
    /// Validates that all required arguments are present
    fn validate_required_arguments(&self, command: &Command, arguments: &[String]) -> Result<(), CliError> {
        let required_args_count = command.get_arguments().iter().filter(|arg| arg.is_required()).count();
        if arguments.len() < required_args_count {
            return Err(CliError::NotEnoughArguments);
        }
        
        // Check if we have excess arguments and if they're allowed
        let total_args_count = command.get_arguments().len();
        if arguments.len() > total_args_count && !command.are_excess_arguments_enabled() {
            return Err(CliError::TooManyArguments);
        }
        
        Ok(())
    }
    
    /// Converts the internal Parser to a JsParser for NAPI exposure
    pub fn to_js_parser(&self) -> JsParser {
        JsParser {
            args: self.args.clone(),
            root_command: None,
        }
    }
}