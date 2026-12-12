use std::io::Write;
use std::{env, io};
pub fn print() {
    print!(
        "AT {}@{}:{}> ",
        env::var("COMPUTERNAME").unwrap_or_else(|_| "Unknown".to_string()),
        env::var("USERNAME").unwrap_or_else(|_| "Unknown".to_string()),
        env::current_dir().unwrap().display()
    );
    io::stdout().flush().unwrap();
}
