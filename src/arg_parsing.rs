use crate::{input, input::user_io};

pub struct command {
    pub input: String,
    pub args: Vec<Vec<String>>,
}

pub fn arg_parsing() -> command {
    let mut commmandd: user_io = input::input();
    let command: Vec<Vec<String>> = split_by_pipe(commmandd.args);
    command {
        input: commmandd.input,
        args: command,
    }
}

fn split_by_pipe(tokens: Vec<String>) -> Vec<Vec<String>> {
    let mut groups: Vec<Vec<String>> = vec![Vec::new()];

    for i in tokens {
        if i == "|" {
            groups.push(Vec::new());
        } else {
            groups.last_mut().unwrap().push(i);
        }
    }

    groups.into_iter().filter(|g| !g.is_empty()).collect()
}
