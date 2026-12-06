use std::io::Write;
use std::{env, io};
pub fn print() {
    print!(
        "AT {}@{}:{}> ",
        env::var("COMPUTERNAME").unwrap(),
        env::var("USERNAME").unwrap(),
        env::current_dir().unwrap().display()
    );
    io::stdout().flush().unwrap();
}
