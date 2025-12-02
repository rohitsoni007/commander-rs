//! Argument implementation for the CLI tool

use napi_derive::napi;

/// Represents an argument in the CLI (JavaScript-friendly version)
#[napi]
pub struct JsArgument {
    /// The name of the argument (e.g., "<file>" or "[output]")
    pub name: String,
    /// The description of the argument
    pub description: String,
    /// Whether the argument is required
    pub required: bool,
    /// Whether the argument can take multiple values
    pub multiple: bool,
    /// Whether the argument has a custom processor function
    pub has_custom_processor: bool,
    /// The allowed values for this argument (choice constraints)
    pub choices: Option<Vec<String>>,
    /// The default value for the argument (if any)
    pub default_value: Option<String>,
    /// The group/category for this argument in help text
    pub group: Option<String>,
}

/// Represents an argument in the CLI
#[derive(Clone)]
pub struct Argument {
    /// The name of the argument (e.g., "<file>" or "[output]")
    name: String,
    /// The description of the argument
    description: String,
    /// Whether the argument is required
    required: bool,
    /// Whether the argument can take multiple values
    multiple: bool,
    /// Whether the argument has a custom processor function
    has_custom_processor: bool,
    /// The allowed values for this argument (choice constraints)
    choices: Option<Vec<String>>,
    /// The default value for the argument (if any)
    default_value: Option<String>,
    /// The group/category for this argument in help text
    group: Option<String>,
}

impl Argument {
    /// Creates a new argument with the given name
    pub fn new(name: &str) -> Self {
        // Determine if the argument is required based on the syntax
        let required = name.starts_with('<') && name.ends_with('>');
        let multiple = name.contains("...");
        
        Argument {
            name: name.to_string(),
            description: String::new(),
            required,
            multiple,
            has_custom_processor: false, // By default, arguments don't have custom processors
            choices: None, // By default, arguments don't have choice constraints
            default_value: None,
            group: None, // By default, arguments don't have a group
        }
    }

    /// Sets the description for the argument
    pub fn description(mut self, description: &str) -> Self {
        self.description = description.to_string();
        self
    }

    /// Sets whether the argument is required
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Sets whether the argument can take multiple values
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Sets the default value for the argument
    pub fn default_value(mut self, default_value: &str) -> Self {
        self.default_value = Some(default_value.to_string());
        self
    }

    /// Sets whether the argument has a custom processor function
    pub fn with_custom_processor(mut self, has_custom_processor: bool) -> Self {
        self.has_custom_processor = has_custom_processor;
        self
    }

    /// Sets the allowed values for this argument (choice constraints)
    pub fn choices(mut self, choices: Vec<&str>) -> Self {
        self.choices = Some(choices.into_iter().map(|s| s.to_string()).collect());
        self
    }

    /// Sets the group/category for this argument (used in help text)
    pub fn group(mut self, group: &str) -> Self {
        self.group = Some(group.to_string());
        self
    }

    /// Gets the name of the argument
    pub fn get_name(&self) -> &str {
        &self.name
    }

    /// Gets the description of the argument
    pub fn get_description(&self) -> &str {
        &self.description
    }

    /// Checks if the argument is required
    pub fn is_required(&self) -> bool {
        self.required
    }

    /// Checks if the argument can take multiple values
    pub fn is_multiple(&self) -> bool {
        self.multiple
    }

    /// Gets the default value for the argument
    pub fn get_default_value(&self) -> Option<&str> {
        self.default_value.as_deref()
    }

    /// Checks if the argument has a custom processor function
    pub fn uses_custom_processor(&self) -> bool {
        self.has_custom_processor
    }

    /// Gets the allowed values for this argument (choice constraints)
    pub fn get_choices(&self) -> Option<&[String]> {
        self.choices.as_deref()
    }

    /// Gets the group/category for this argument
    pub fn get_group(&self) -> Option<&str> {
        self.group.as_deref()
    }
    
    /// Converts the internal Argument to a JsArgument for NAPI exposure
    pub fn to_js_argument(&self) -> JsArgument {
        JsArgument {
            name: self.name.clone(),
            description: self.description.clone(),
            required: self.required,
            multiple: self.multiple,
            has_custom_processor: self.has_custom_processor,
            choices: self.choices.clone(),
            default_value: self.default_value.clone(),
            group: self.group.clone(),
        }
    }
}