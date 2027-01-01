use shell::Operation;
use std::collections::HashMap;
use std::path::PathBuf;
pub fn cmd_list_pipe() -> HashMap<
    String,
    fn(&Operation, &Vec<&str>, &mut PathBuf, &Option<shell::BuffBox>) -> Result<String, String>,
> {
    let mut cmd_list_pipe: HashMap<
        String,
        fn(&Operation, &Vec<&str>, &mut PathBuf, &Option<shell::BuffBox>) -> Result<String, String>,
    > = HashMap::new();
    cmd_list_pipe.insert(
        "目录下文件".to_string(),
        |op, _user_io, _work_path, buff_box| op.ls(_user_io, _work_path, &buff_box),
    );
    cmd_list_pipe.insert("ls".to_string(), |op, _user_io, _work_path, buff_box| {
        op.ls(_user_io, _work_path, &buff_box)
    });

    cmd_list_pipe.insert("dir".to_string(), |op, _user_io, _work_path, buff_box| {
        op.ls(_user_io, _work_path, &buff_box)
    });
    cmd_list_pipe.insert("echo".to_string(), |op, _user_io, _work_path, buff_box| {
        op.echo(_user_io, _work_path, &buff_box)
    });
    cmd_list_pipe.insert(
        "打印".to_string(),
        |op, _user_io, _work_path, buff_box| op.echo(_user_io, _work_path, &buff_box),
    );
    cmd_list_pipe.insert("print".to_string(), |op, _user_io, _work_path, buff_box| {
        op.echo(_user_io, _work_path, &buff_box)
    });
    cmd_list_pipe.insert(
        "println".to_string(),
        |op, _user_io, _work_path, buff_box| op.echo(_user_io, _work_path, &buff_box),
    );
    cmd_list_pipe.insert(
        "printf".to_string(),
        |op, _user_io, _work_path, buff_box| op.echo(_user_io, _work_path, &buff_box),
    );
    cmd_list_pipe.insert(
        "println!".to_string(),
        |op, _user_io, _work_path, buff_box| op.echo(_user_io, _work_path, &buff_box),
    );

    cmd_list_pipe.insert("cat".to_string(), |op, _user_io, _work_path, buff_box| {
        op.cat(_user_io, _work_path, &buff_box)
    });
    cmd_list_pipe.insert(
        "文件内容".to_string(),
        |op, _user_io, _work_path, buff_box| op.cat(_user_io, _work_path, &buff_box),
    );

    cmd_list_pipe.insert("grep".to_string(), |op, _user_io, _work_path, buff_box| {
        op.grep(_user_io, _work_path, &buff_box)
    });
    cmd_list_pipe.insert(
        "包含".to_string(),
        |op, _user_io, _work_path, buff_box| op.grep(_user_io, _work_path, &buff_box),
    );
    cmd_list_pipe.insert(
        "包括".to_string(),
        |op, _user_io, _work_path, buff_box| op.grep(_user_io, _work_path, &buff_box),
    );
    cmd_list_pipe.insert(
        "Select-String".to_string(),
        |op, _user_io, _work_path, buff_box| op.grep(_user_io, _work_path, &buff_box),
    );
    cmd_list_pipe.insert("sls".to_string(), |op, _user_io, _work_path, buff_box| {
        op.grep(_user_io, _work_path, &buff_box)
    });
    cmd_list_pipe.insert("pwd".to_string(), |op, _user_io, _work_path, buff_box| {
        op.pwd(_user_io, _work_path, &buff_box)
    });
    cmd_list_pipe.insert("当前目录".to_string(), |op, _user_io, _work_path, buff_box| {
        op.pwd(_user_io, _work_path, &buff_box)
    });
    cmd_list_pipe.insert("当前路径".to_string(), |op, _user_io, _work_path, buff_box| {
        op.pwd(_user_io, _work_path, &buff_box)
    });
    cmd_list_pipe
}
