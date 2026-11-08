use std::{env, path::PathBuf};
use shell::{Operation};

mod ascii_picture;
mod cmd_list_pipe;
mod pipe;
mod print;
mod input;
mod arg_parsing;

fn main() {
    let pipe_list = cmd_list_pipe::cmd_list_pipe();
    ascii_picture::ascii_picture();
    loop {
        let mut work_path: PathBuf = env::current_dir().unwrap();
        let operation1: Operation = Operation{
            home_path : env::home_dir().unwrap(),
        };
        
        pipe::pipe(operation1, &mut work_path);

    }
}


