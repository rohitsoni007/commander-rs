//! Tests for action handler functionality

use myaddon::Command;
use std::sync::{Arc, Mutex};

#[test]
fn test_action_handler_execution() {
    // Create a shared variable to track if the action was called
    let called = Arc::new(Mutex::new(false));
    let called_clone = called.clone();
    
    // Create a command with an action handler
    let command = Command::new("test")
        .description("A test command")
        .action(move |_args, _options| {
            let mut called = called_clone.lock().unwrap();
            *called = true;
        });
    
    // Execute the command
    command.execute(&vec![], &std::collections::HashMap::new());
    
    // Check that the action was called
    let called = called.lock().unwrap();
    assert!(*called);
}

#[test]
fn test_action_handler_with_args_and_options() {
    // Create shared variables to capture args and options
    let args_capture = Arc::new(Mutex::new(Vec::<String>::new()));
    let options_capture = Arc::new(Mutex::new(std::collections::HashMap::<String, String>::new()));
    
    let args_clone = args_capture.clone();
    let options_clone = options_capture.clone();
    
    // Create a command with an action handler
    let command = Command::new("test")
        .description("A test command")
        .action(move |args, options| {
            let mut args_cap = args_clone.lock().unwrap();
            *args_cap = args.to_vec();
            
            let mut options_cap = options_clone.lock().unwrap();
            *options_cap = options.clone();
        });
    
    // Prepare test data
    let test_args = vec!["arg1".to_string(), "arg2".to_string()];
    let mut test_options = std::collections::HashMap::new();
    test_options.insert("--verbose".to_string(), "true".to_string());
    test_options.insert("--output".to_string(), "file.txt".to_string());
    
    // Execute the command
    command.execute(&test_args, &test_options);
    
    // Check that the args and options were captured correctly
    let args_cap = args_capture.lock().unwrap();
    let options_cap = options_capture.lock().unwrap();
    
    assert_eq!(*args_cap, test_args);
    assert_eq!(*options_cap, test_options);
}