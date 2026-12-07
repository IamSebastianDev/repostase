/// Turns an error into the message the window shows.
pub fn describe_error(error: anyhow::Error) -> String {
    // `{:#}` includes the chain of causes, not only the outermost message.
    format!("{error:#}")
}
