#!/usr/bin/env node

// This is a CLI entry point that demonstrates how to use the Rust-based CLI functionality
const myAddon = require('../index.js');
console.log("🚀 ~ myAddon:", myAddon)

function main() {
  // Get command line arguments
  const args = process.argv.slice(2);
  
  // Create a new command
  const program = new myAddon.Command('rust-cli');
  
  // Set description and version
  program.description('A CLI tool built with Rust, inspired by commander.js');
  program.version('1.0.0');
  
  // Add a simple option
  const verboseOption = new myAddon.CmdOption('-v, --verbose');
  verboseOption.description('Enable verbose output');
  program.addOption(verboseOption);
  
  // Add a simple argument
  const fileArgument = new myAddon.Argument('<file>');
  fileArgument.description('The file to process');
  program.addArgument(fileArgument);
  
  // Create parser and parse arguments
  const parser = new myAddon.Parser(['program', ...args]);
  parser.command(program);
  
  try {
    const result = parser.parse();
    
    // Display parsed information
    console.log('Command:', program.getName());
    console.log('Description:', program.getDescription());
    console.log('Version:', program.getVersion());
    console.log('Arguments:', result.getArguments());
    console.log('Options:', result.getOptions());
  } catch (error) {
    console.error('Error:', error.message);
    process.exit(1);
  }
}

// Run the main function
if (require.main === module) {
  main();
}

module.exports = main;