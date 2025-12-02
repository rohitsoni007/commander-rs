#![deny(clippy::all)]

use napi_derive::napi;

// Core modules for the CLI tool
pub mod core {
    pub mod command;
    pub mod option;
    pub mod argument;
    pub mod parser;
    pub mod help;
    pub mod error;
    pub mod utils;
}

// Re-export the main types for easier access
pub use core::command::{Command, JsCommand};
pub use core::option::{CmdOption, JsCmdOption};
pub use core::argument::{Argument, JsArgument};
pub use core::parser::{Parser, JsParser, ParseResult, JsParseResult};
pub use core::help::Help;
pub use core::error::{CliError, Result};

// Export the main classes and functions to Node.js
#[napi]
pub fn create_command(name: String) -> JsCommand {
    Command::new(&name).to_js_command()
}

#[napi]
pub fn create_option(flags: String) -> JsCmdOption {
    CmdOption::new(&flags).to_js_cmd_option()
}

#[napi]
pub fn create_argument(name: String) -> JsArgument {
    Argument::new(&name).to_js_argument()
}

#[napi]
pub fn create_parser(args: Vec<String>) -> JsParser {
    Parser::new(args).to_js_parser()
}

// Keep the original plus_100 function for compatibility
#[napi]
pub fn plus100(input: u32) -> u32 {
  input + 100
}