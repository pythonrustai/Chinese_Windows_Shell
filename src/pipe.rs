use crate::{arg_parsing};
use crate::Operation;
use std::{env, path::PathBuf, process};

pub fn pipe(operation1: Operation, _work_path: &mut std::path::PathBuf) {
    let mut work_path: PathBuf = env::current_dir().unwrap();
    let command: Vec<Vec<String>> = arg_parsing::arg_parsing();
    let mut buff_box1: Option<shell::buff_box> = None;
    for i in command {
        let mut pipe_return_waring: Result<String, String> = Ok("".to_string());
        let mut user_io: Vec<&str> = Vec::new();
        for j in i.iter() {
            user_io.push(j.as_str());
        }
        match &i[0].trim() {
            &"切换目录" | &"cd" => {
                operation1.cd(&user_io ,&mut work_path, &buff_box1);
            },
            &"目录下文件" | &"ls" | &"dir" => {
                pipe_return_waring = operation1.ls(&user_io ,&mut work_path, &buff_box1);
            },
            &"退出" | &"exit" | &"quit" => process::exit(0),
            &"当前目录" | &"pwd" => {
                pipe_return_waring = operation1.pwd(&user_io, &mut work_path, &buff_box1);
            },
            &"echo" | &"打印" | &"print" | &"printf" | &"println" | &"println!" => {
                pipe_return_waring = operation1.echo(&user_io ,&mut work_path, &buff_box1);
            },
            &"文件内容" | &"cat" => {
                pipe_return_waring = operation1.cat(&user_io ,&mut work_path, &buff_box1);
            },
            &"grep" | &"包含" | &"包括" | &"Select-String" | &"sls" => {
                pipe_return_waring = operation1.grep(&user_io ,&mut work_path, &buff_box1);
            },
            &"复制" | &"cp" | &"copy" => {
                operation1.cp(&user_io ,&mut work_path, &buff_box1);
            },
            &"" => continue,
            &"rm" | &"删除" | &"rmdir" | &"remove" | &"del" | &"delete" => {
                operation1.rm(&user_io ,&mut work_path, &buff_box1);
            },
            
            &"mkdir" | &"mk" | &"新建文件夹" | &"新文件夹" | &"创建目录" => {
                operation1.mkdir(&user_io ,&mut work_path, &buff_box1);
            },
            &"touch" | &"New-Item" | &"ni" | &"新建文件" | &"新文件" | &"创建文件" | &"type" => {
                operation1.touch(&user_io ,&mut work_path, &buff_box1);
            },
            
            _ => {
                println!("命令不存在，输入\x1b[1;31m{}\x1b[0m", i[0]);
            }
        }
        match pipe_return_waring {
            Ok(q) => {
           buff_box1 = Some(shell::buff_box { buff_box: q });
        }
        Err(e) => {
            println!("命令执行错误，错误: \x1b[1;31m{}\x1b[0m, 后面的内容会连锁报错", e);
        }
        }
    }
}