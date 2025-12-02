//! Command implementation for the CLI tool

use std::collections::HashMap;
use napi_derive::napi;

/// Represents a command in the CLI
#[napi]
#[derive(Clone)]
pub struct JsCommand {
    /// The name of the command
    pub name: String,
    /// The description of the command
    pub description: String,
    /// The version of the command
    pub version: String,
    /// Whether this is the default command
    pub is_default: bool,
    /// The alias for this command
    pub alias: Option<String>,
    /// Whether this command is an executable
    pub is_executable: bool,
    /// The path to the executable file
    pub executable_path: Option<String>,
    /// Custom help commands for this command
    pub help_commands: Vec<String>,
    /// Whether to enable positional options
    pub enable_positional_options: bool,
    /// Whether to enable pass-through options
    pub enable_pass_through_options: bool,
    /// Whether to enable unknown option handling
    pub enable_unknown_options: bool,
    /// Whether to enable excess argument handling
    pub enable_excess_arguments: bool,
}

/// Represents a command in the CLI (internal implementation)
pub struct Command {
    /// The name of the command
    name: String,
    /// The description of the command
    description: String,
    /// The version of the command
    version: String,
    /// The subcommands of this command
    subcommands: Vec<Command>,
    /// Whether this is the default command
    is_default: bool,
    /// The alias for this command
    alias: Option<String>,
    /// The options for this command
    options: Vec<crate::core::option::CmdOption>,
    /// The arguments for this command
    arguments: Vec<crate::core::argument::Argument>,
    /// The synchronous action handler for this command
    action: Option<Box<dyn Fn(&[String], &std::collections::HashMap<String, String>) + Send + Sync>>,
    /// The asynchronous action handler for this command
    async_action: Option<Box<dyn Fn(&[String], &std::collections::HashMap<String, String>) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>> + Send + Sync>>,
    /// Whether this command is an executable
    is_executable: bool,
    /// The path to the executable file
    executable_path: Option<String>,
    /// Custom help commands for this command
    help_commands: Vec<String>,
    /// Custom exit codes for different error types
    custom_exit_codes: HashMap<String, i32>,
    /// Pre-action hook
    pre_action_hook: Option<Box<dyn Fn(&[String], &std::collections::HashMap<String, String>) + Send + Sync>>,
    /// Post-action hook
    post_action_hook: Option<Box<dyn Fn(&[String], &std::collections::HashMap<String, String>) + Send + Sync>>,
    /// Pre-subcommand hook
    pre_subcommand_hook: Option<Box<dyn Fn(&str, &[String], &std::collections::HashMap<String, String>) + Send + Sync>>,
    /// Whether to enable positional options
    enable_positional_options: bool,
    /// Whether to enable pass-through options
    enable_pass_through_options: bool,
    /// Whether to enable unknown option handling
    enable_unknown_options: bool,
    /// Whether to enable excess argument handling
    enable_excess_arguments: bool,
    /// Custom output handler
    custom_output_handler: Option<Box<dyn Fn(&str) + Send + Sync>>,
    /// Custom exit handler
    custom_exit_handler: Option<Box<dyn Fn(i32) + Send + Sync>>,
}

impl Command {
    /// Creates a new command with the given name
    pub fn new(name: &str) -> Self {
        Command {
            name: name.to_string(),
            description: String::new(),
            version: String::new(),
            subcommands: Vec::new(),
            is_default: false,
            alias: None,
            options: Vec::new(),
            arguments: Vec::new(),
            action: None,
            async_action: None,
            is_executable: false,
            executable_path: None,
            help_commands: vec!["--help".to_string(), "-h".to_string()], // Default help commands
            custom_exit_codes: HashMap::new(),
            pre_action_hook: None,
            post_action_hook: None,
            pre_subcommand_hook: None,
            enable_positional_options: false, // Default: disabled
            enable_pass_through_options: false, // Default: disabled
            enable_unknown_options: false, // Default: disabled (strict mode)
            enable_excess_arguments: true, // Default: enabled (allow excess arguments)
            custom_output_handler: None,
            custom_exit_handler: None,
        }
    }

    /// Sets the description for the command
    pub fn description(mut self, description: &str) -> Self {
        self.description = description.to_string();
        self
    }

    /// Sets the version for the command
    pub fn version(mut self, version: &str) -> Self {
        self.version = version.to_string();
        self
    }

    /// Adds a subcommand to this command
    pub fn add_command(&mut self, command: Command) {
        self.subcommands.push(command);
    }
    
    /// Adds an option to this command
    pub fn add_option(&mut self, option: crate::core::option::CmdOption) {
        self.options.push(option);
    }
    
    /// Adds an argument to this command
    pub fn add_argument(&mut self, argument: crate::core::argument::Argument) {
        self.arguments.push(argument);
    }
    
    /// Sets the synchronous action handler for this command
    pub fn action<F>(mut self, handler: F) -> Self 
    where
        F: Fn(&[String], &std::collections::HashMap<String, String>) + Send + Sync + 'static,
    {
        self.action = Some(Box::new(handler));
        self
    }
    
    /// Sets the asynchronous action handler for this command
    pub fn async_action<F, Fut>(mut self, handler: F) -> Self 
    where
        F: Fn(&[String], &std::collections::HashMap<String, String>) -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = ()> + Send + 'static,
    {
        self.async_action = Some(Box::new(move |args, options| {
            Box::pin(handler(args, options))
        }));
        self
    }
    
    /// Marks this command as an executable with the given path
    pub fn executable(mut self, path: &str) -> Self {
        self.is_executable = true;
        self.executable_path = Some(path.to_string());
        self
    }

    /// Sets this command as the default command
    pub fn default(mut self, is_default: bool) -> Self {
        self.is_default = is_default;
        self
    }

    /// Sets an alias for this command
    pub fn alias(mut self, alias: &str) -> Self {
        self.alias = Some(alias.to_string());
        self
    }

    /// Sets custom help commands for this command
    pub fn help_commands(mut self, commands: Vec<&str>) -> Self {
        self.help_commands = commands.into_iter().map(|s| s.to_string()).collect();
        self
    }
    
    /// Sets a custom exit code for a specific error type
    pub fn exit_code(mut self, error_type: &str, code: i32) -> Self {
        self.custom_exit_codes.insert(error_type.to_string(), code);
        self
    }
    
    /// Sets a pre-action hook for this command
    pub fn pre_action<F>(mut self, hook: F) -> Self 
    where
        F: Fn(&[String], &std::collections::HashMap<String, String>) + Send + Sync + 'static,
    {
        self.pre_action_hook = Some(Box::new(hook));
        self
    }
    
    /// Sets a post-action hook for this command
    pub fn post_action<F>(mut self, hook: F) -> Self 
    where
        F: Fn(&[String], &std::collections::HashMap<String, String>) + Send + Sync + 'static,
    {
        self.post_action_hook = Some(Box::new(hook));
        self
    }
    
    /// Sets a pre-subcommand hook for this command
    pub fn pre_subcommand<F>(mut self, hook: F) -> Self 
    where
        F: Fn(&str, &[String], &std::collections::HashMap<String, String>) + Send + Sync + 'static,
    {
        self.pre_subcommand_hook = Some(Box::new(hook));
        self
    }
    
    /// Enables or disables positional options support
    pub fn enable_positional_options(mut self, enable: bool) -> Self {
        self.enable_positional_options = enable;
        self
    }
    
    /// Enables or disables pass-through options functionality
    pub fn enable_pass_through_options(mut self, enable: bool) -> Self {
        self.enable_pass_through_options = enable;
        self
    }
    
    /// Enables or disables unknown option handling
    pub fn enable_unknown_options(mut self, enable: bool) -> Self {
        self.enable_unknown_options = enable;
        self
    }
    
    /// Enables or disables excess argument handling
    pub fn enable_excess_arguments(mut self, enable: bool) -> Self {
        self.enable_excess_arguments = enable;
        self
    }
    
    /// Sets a custom output handler
    pub fn set_output_handler<F>(mut self, handler: F) -> Self 
    where
        F: Fn(&str) + Send + Sync + 'static,
    {
        self.custom_output_handler = Some(Box::new(handler));
        self
    }
    
    /// Sets a custom exit handler
    pub fn set_exit_handler<F>(mut self, handler: F) -> Self 
    where
        F: Fn(i32) + Send + Sync + 'static,
    {
        self.custom_exit_handler = Some(Box::new(handler));
        self
    }
    
    /// Gets the custom exit code for an error type, or None if not set
    pub fn get_custom_exit_code(&self, error_type: &str) -> Option<i32> {
        self.custom_exit_codes.get(error_type).copied()
    }

    /// Gets the name of the command
    pub fn get_name(&self) -> &str {
        &self.name
    }

    /// Gets the description of the command
    pub fn get_description(&self) -> &str {
        &self.description
    }

    /// Gets the version of the command
    pub fn get_version(&self) -> &str {
        &self.version
    }

    /// Gets the subcommands of this command
    pub fn get_subcommands(&self) -> &[Command] {
        &self.subcommands
    }
    
    /// Gets the options for this command
    pub fn get_options(&self) -> &[crate::core::option::CmdOption] {
        &self.options
    }
    
    /// Gets the arguments for this command
    pub fn get_arguments(&self) -> &[crate::core::argument::Argument] {
        &self.arguments
    }

    /// Checks if this command is the default command
    pub fn is_default(&self) -> bool {
        self.is_default
    }

    /// Gets the alias for this command
    pub fn get_alias(&self) -> Option<&str> {
        self.alias.as_deref()
    }

    /// Gets the custom help commands for this command
    pub fn get_help_commands(&self) -> &[String] {
        &self.help_commands
    }

    /// Checks if positional options are enabled
    pub fn are_positional_options_enabled(&self) -> bool {
        self.enable_positional_options
    }

    /// Checks if pass-through options are enabled
    pub fn are_pass_through_options_enabled(&self) -> bool {
        self.enable_pass_through_options
    }

    /// Checks if unknown options are enabled
    pub fn are_unknown_options_enabled(&self) -> bool {
        self.enable_unknown_options
    }

    /// Checks if excess arguments are enabled
    pub fn are_excess_arguments_enabled(&self) -> bool {
        self.enable_excess_arguments
    }

    /// Gets the custom output handler
    pub fn get_output_handler(&self) -> Option<&Box<dyn Fn(&str) + Send + Sync>> {
        self.custom_output_handler.as_ref()
    }

    /// Gets the custom exit handler
    pub fn get_exit_handler(&self) -> Option<&Box<dyn Fn(i32) + Send + Sync>> {
        self.custom_exit_handler.as_ref()
    }

    /// Finds the default subcommand
    pub fn find_default_subcommand(&self) -> Option<&Command> {
        self.subcommands.iter().find(|cmd| cmd.is_default())
    }

    /// Finds a subcommand by name or alias
    pub fn find_subcommand(&self, name: &str) -> Option<&Command> {
        self.subcommands.iter().find(|cmd| {
            cmd.get_name() == name || cmd.get_alias() == Some(name)
        })
    }
    
    /// Executes the synchronous action handler for this command with lifecycle hooks
    pub fn execute(&self, args: &[String], options: &std::collections::HashMap<String, String>) {
        // Call pre-action hook if it exists
        if let Some(ref hook) = self.pre_action_hook {
            hook(args, options);
        }
        
        // Call the main action handler
        if let Some(ref action) = self.action {
            action(args, options);
        }
        
        // Call post-action hook if it exists
        if let Some(ref hook) = self.post_action_hook {
            hook(args, options);
        }
    }
    
    /// Executes the asynchronous action handler for this command with lifecycle hooks
    pub async fn execute_async(&self, args: &[String], options: &std::collections::HashMap<String, String>) {
        // Call pre-action hook if it exists
        if let Some(ref hook) = self.pre_action_hook {
            hook(args, options);
        }
        
        // Call the main action handler
        if let Some(ref async_action) = self.async_action {
            async_action(args, options).await;
        } else if let Some(ref action) = self.action {
            // Fall back to synchronous action if no async action is defined
            action(args, options);
        }
        
        // Call post-action hook if it exists
        if let Some(ref hook) = self.post_action_hook {
            hook(args, options);
        }
    }
    
    /// Calls the pre-subcommand hook if it exists
    pub fn call_pre_subcommand_hook(&self, subcommand_name: &str, args: &[String], options: &std::collections::HashMap<String, String>) {
        if let Some(ref hook) = self.pre_subcommand_hook {
            hook(subcommand_name, args, options);
        }
    }
    
    /// Checks if this command is an executable
    pub fn is_executable(&self) -> bool {
        self.is_executable
    }
    
    /// Gets the executable path for this command
    pub fn get_executable_path(&self) -> Option<&str> {
        self.executable_path.as_deref()
    }
    
    /// Converts the internal Command to a JsCommand for NAPI exposure
    pub fn to_js_command(&self) -> JsCommand {
        JsCommand {
            name: self.name.clone(),
            description: self.description.clone(),
            version: self.version.clone(),
            is_default: self.is_default,
            alias: self.alias.clone(),
            is_executable: self.is_executable,
            executable_path: self.executable_path.clone(),
            help_commands: self.help_commands.clone(),
            enable_positional_options: self.enable_positional_options,
            enable_pass_through_options: self.enable_pass_through_options,
            enable_unknown_options: self.enable_unknown_options,
            enable_excess_arguments: self.enable_excess_arguments,
        }
    }

}