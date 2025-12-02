#[cfg(test)]
mod tests {
    use myaddon::Command;

    #[test]
    fn test_command_can_register_hooks() {
        // Test that we can create a command with all types of hooks
        let cmd = Command::new("test")
            .pre_action(|_args, _options| {
                // Pre-action hook
            })
            .action(|_args, _options| {
                // Main action
            })
            .post_action(|_args, _options| {
                // Post-action hook
            })
            .pre_subcommand(|_subcommand_name, _args, _options| {
                // Pre-subcommand hook
            });
        
        assert_eq!(cmd.get_name(), "test");
    }
}