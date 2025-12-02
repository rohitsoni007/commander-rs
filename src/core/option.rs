//! Option implementation for the CLI tool

use napi_derive::napi;

/// Represents an option in the CLI (JavaScript-friendly version)
#[napi]
pub struct JsCmdOption {
    /// The flags for the option (e.g., "-v, --verbose")
    pub flags: String,
    /// The description of the option
    pub description: String,
    /// Whether the option takes a value
    pub takes_value: bool,
    /// Whether the option is required
    pub required: bool,
    /// Whether the option is boolean (does not take a value)
    pub boolean: bool,
    /// Whether the option takes an optional value (can have a value or not)
    pub optional_value: bool,
    /// Whether the option takes multiple values (variadic)
    pub variadic: bool,
    /// Whether the option can be negated (e.g., --no-option to disable)
    pub negatable: bool,
    /// Whether the option has a custom processor function
    pub has_custom_processor: bool,
    /// The allowed values for this option (choice constraints)
    pub choices: Option<Vec<String>>,
    /// The environment variable to use as fallback
    pub env_var: Option<String>,
    /// The default value for the option (if any)
    pub default_value: Option<String>,
    /// The name to display for the value in help text
    pub value_name: Option<String>,
    /// The group/category for this option in help text
    pub group: Option<String>,
}

/// Represents an option in the CLI
#[derive(Clone)]
pub struct CmdOption {
    /// The flags for the option (e.g., "-v, --verbose")
    flags: String,
    /// The description of the option
    description: String,
    /// Whether the option takes a value
    takes_value: bool,
    /// Whether the option is required
    required: bool,
    /// Whether the option is boolean (does not take a value)
    boolean: bool,
    /// Whether the option takes an optional value (can have a value or not)
    optional_value: bool,
    /// Whether the option takes multiple values (variadic)
    variadic: bool,
    /// Whether the option can be negated (e.g., --no-option to disable)
    negatable: bool,
    /// Whether the option has a custom processor function
    has_custom_processor: bool,
    /// The allowed values for this option (choice constraints)
    choices: Option<Vec<String>>,
    /// The environment variable to use as fallback
    env_var: Option<String>,
    /// The default value for the option (if any)
    default_value: Option<String>,
    /// The name to display for the value in help text
    value_name: Option<String>,
    /// The group/category for this option in help text
    group: Option<String>,
}

impl CmdOption {
    /// Creates a new option with the given flags
    pub fn new(flags: &str) -> Self {
        CmdOption {
            flags: flags.to_string(),
            description: String::new(),
            takes_value: false,
            required: false,
            boolean: true, // By default, options are boolean
            optional_value: false, // By default, options don't take optional values
            variadic: false, // By default, options are not variadic
            negatable: false, // By default, options are not negatable
            has_custom_processor: false, // By default, options don't have custom processors
            choices: None, // By default, options don't have choice constraints
            env_var: None, // By default, options don't have environment variable fallbacks
            default_value: None,
            value_name: None,
            group: None, // By default, options don't have a group
        }
    }

    /// Sets the description for the option
    pub fn description(mut self, description: &str) -> Self {
        self.description = description.to_string();
        self
    }

    /// Sets whether the option takes a value
    pub fn takes_value(mut self, takes_value: bool) -> Self {
        self.takes_value = takes_value;
        self.boolean = !takes_value; // If it takes a value, it's not boolean
        self
    }

    /// Sets whether the option is required
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Sets the default value for the option
    pub fn default_value(mut self, default_value: &str) -> Self {
        self.default_value = Some(default_value.to_string());
        self
    }

    /// Sets whether the option takes an optional value
    pub fn optional_value(mut self, optional_value: bool) -> Self {
        self.optional_value = optional_value;
        // If it takes an optional value, it also takes a value but is not boolean
        if optional_value {
            self.takes_value = true;
            self.boolean = false;
        }
        self
    }

    /// Sets whether the option takes multiple values (variadic)
    pub fn variadic(mut self, variadic: bool) -> Self {
        self.variadic = variadic;
        // If it's variadic, it also takes a value but is not boolean
        if variadic {
            self.takes_value = true;
            self.boolean = false;
        }
        self
    }

    /// Sets whether the option can be negated (e.g., --no-option to disable)
    pub fn negatable(mut self, negatable: bool) -> Self {
        self.negatable = negatable;
        self
    }

    /// Sets whether the option has a custom processor function
    pub fn with_custom_processor(mut self, has_custom_processor: bool) -> Self {
        self.has_custom_processor = has_custom_processor;
        self
    }

    /// Sets the allowed values for this option (choice constraints)
    pub fn choices(mut self, choices: Vec<&str>) -> Self {
        self.choices = Some(choices.into_iter().map(|s| s.to_string()).collect());
        self
    }

    /// Sets the environment variable to use as fallback for this option
    pub fn env(mut self, env_var: &str) -> Self {
        self.env_var = Some(env_var.to_string());
        self
    }

    /// Sets the value name for the option (used in help text)
    pub fn value_name(mut self, value_name: &str) -> Self {
        self.value_name = Some(value_name.to_string());
        self
    }

    /// Sets the group/category for this option (used in help text)
    pub fn group(mut self, group: &str) -> Self {
        self.group = Some(group.to_string());
        self
    }

    /// Gets the flags for the option
    pub fn get_flags(&self) -> &str {
        &self.flags
    }

    /// Gets the description of the option
    pub fn get_description(&self) -> &str {
        &self.description
    }

    /// Checks if the option takes a value
    pub fn does_take_value(&self) -> bool {
        self.takes_value
    }

    /// Checks if the option is boolean (does not take a value)
    pub fn is_boolean(&self) -> bool {
        self.boolean
    }

    /// Checks if the option is required
    pub fn is_required(&self) -> bool {
        self.required
    }

    /// Gets the default value for the option
    pub fn get_default_value(&self) -> Option<&str> {
        self.default_value.as_deref()
    }

    /// Checks if the option takes an optional value
    pub fn has_optional_value(&self) -> bool {
        self.optional_value
    }

    /// Checks if the option takes multiple values (variadic)
    pub fn is_variadic(&self) -> bool {
        self.variadic
    }

    /// Checks if the option can be negated (e.g., --no-option to disable)
    pub fn is_negatable(&self) -> bool {
        self.negatable
    }

    /// Checks if the option has a custom processor function
    pub fn uses_custom_processor(&self) -> bool {
        self.has_custom_processor
    }

    /// Gets the allowed values for this option (choice constraints)
    pub fn get_choices(&self) -> Option<&[String]> {
        self.choices.as_deref()
    }

    /// Gets the environment variable to use as fallback for this option
    pub fn get_env_var(&self) -> Option<&str> {
        self.env_var.as_deref()
    }

    /// Gets the value name for the option
    pub fn get_value_name(&self) -> Option<&str> {
        self.value_name.as_deref()
    }

    /// Gets the group/category for this option
    pub fn get_group(&self) -> Option<&str> {
        self.group.as_deref()
    }
    
    /// Converts the internal CmdOption to a JsCmdOption for NAPI exposure
    pub fn to_js_cmd_option(&self) -> JsCmdOption {
        JsCmdOption {
            flags: self.flags.clone(),
            description: self.description.clone(),
            takes_value: self.takes_value,
            required: self.required,
            boolean: self.boolean,
            optional_value: self.optional_value,
            variadic: self.variadic,
            negatable: self.negatable,
            has_custom_processor: self.has_custom_processor,
            choices: self.choices.clone(),
            env_var: self.env_var.clone(),
            default_value: self.default_value.clone(),
            value_name: self.value_name.clone(),
            group: self.group.clone(),
        }
    }
}