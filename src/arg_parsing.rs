use crate::input;

pub fn arg_parsing() -> Vec<Vec<String>>{
    let mut commmandd: Vec<String> = input::input();
    let command: Vec<Vec<String>> = split_by_pipe(commmandd);
    command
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