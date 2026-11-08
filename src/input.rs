use std::io;
use crate::print::print;
pub fn input() -> Vec<String> {
    let mut input_1: String = String::new();
    print();
    io::stdin().read_line(&mut input_1).unwrap();
    let input_1 = input_1.trim();
    let commandd: Vec<&str> = input_1.split_whitespace().collect::<Vec<&str>>();
    let mut command: Vec<String> = Vec::new();
    for iterm in commandd {
        command.push(iterm.to_string());
    }
    command

}