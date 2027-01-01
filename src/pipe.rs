use crate::Operation;
use crate::{arg_parsing, cmd_list_pipe};
use regex::Regex;
use std::{env, io, io::Write, path::PathBuf, process};

enum Re {
    Yes(Result<String, String>),
    No,
}

pub fn pipe(operation1: Operation, _work_path: &mut std::path::PathBuf) {
    let pipe_list: std::collections::HashMap<
        String,
        fn(&Operation, &Vec<&str>, &mut PathBuf, &Option<shell::BuffBox>) -> Result<String, String>,
    > = cmd_list_pipe::cmd_list_pipe();
    let mut work_path: PathBuf = env::current_dir().unwrap();
    let command: arg_parsing::Command = arg_parsing::arg_parsing();
    let mut buff_box1: Option<shell::BuffBox> = None;
    for i in command.args.iter() {
        let mut pipe_return_waring: Result<String, String> = Ok("".to_string());
        let mut user_io: Vec<&str> = Vec::new();
        for j in i.iter() {
            user_io.push(j.as_str());
        }
        match pipe_list.get(&user_io[0].trim().to_string()) {
            Some(f) => {
                pipe_return_waring = f(&operation1, &user_io, &mut work_path, &buff_box1);
            }
            None => {
                match &user_io[0].trim() {
                    &"切换目录" | &"cd" => {
                        operation1.cd(&user_io, &mut work_path, &buff_box1);
                    }
                    &"退出" | &"exit" | &"quit" => process::exit(0),
                    &"复制" | &"cp" | &"copy" => {
                        operation1.cp(&user_io, &mut work_path, &buff_box1);
                    }
                    &"" => continue,
                    &"rm" | &"删除" | &"rmdir" | &"remove" | &"del" | &"delete" => {
                        operation1.rm(&user_io, &mut work_path, &buff_box1);
                    }
                    &"mkdir" | &"mk" | &"新建文件夹" | &"新文件夹" | &"创建目录" => {
                        operation1.mkdir(&user_io, &mut work_path, &buff_box1);
                    }
                    &"touch" | &"New-Item" | &"ni" | &"新建文件" | &"新文件" | &"创建文件"
                    | &"type" => {
                        operation1.touch(&user_io, &mut work_path, &buff_box1);
                    }
                    &"help" | &"帮助" => {
                        operation1.help(&user_io);
                    }
                    &"cws_init" => {
                        operation1.cws_init(&user_io);
                    }
                    _ => {
                        let lsfn: Re = ls(&command.input, &operation1, &mut work_path, &buff_box1);
                        match lsfn {
                            Re::Yes(ret) => match ret {
                                Ok(q) => println!("{}", q),
                                Err(e) => println!("错误: {}", e),
                            },
                            Re::No => {
                                let grepfn: Re = grep(
                                    &command.input,
                                    &operation1,
                                    &user_io,
                                    &mut work_path,
                                    &buff_box1,
                                );
                                match grepfn {
                                    Re::Yes(ret) => match ret {
                                        Ok(q) => println!("{}", q),
                                        Err(e) => println!("错误: {}", e),
                                    },
                                    Re::No => {
                                        print!(
                                            "我们无法匹配正则，请问是否愿意交给CMD或PowerShell去执行？(不愿意: 1, CMD: 2, PowerShell: 3): "
                                        );
                                        io::stdout().flush().unwrap();
                                        let mut input = String::new();
                                        io::stdin().read_line(&mut input).unwrap();
                                        match input.trim() {
                                            "1" => {
                                                println!(
                                                    "命令不存在，输入\x1b[1;31m{}\x1b[0m",
                                                    command.input
                                                );
                                            }
                                            "2" => {
                                                operation1.xcmd(&command.input);
                                            }
                                            "3" => {
                                                operation1.xpowershell(&command.input);
                                            }
                                            _ => {
                                                println!("无效的选择，命令未执行。");
                                            }
                                        }
                                    }
                                }
                            }
                        } // println!("命令不存在，输入\x1b[1;31m{}\x1b[0m", i[0]);
                    }
                }
            }
        }
        // &"当前目录" | &"pwd" | &"当前路径" => {
        //     pipe_return_waring = operation1.pwd(&user_io, &mut work_path, &buff_box1);
        // }
        // &"echo" | &"打印" | &"print" | &"printf" | &"println" | &"println!" => {
        //     pipe_return_waring = operation1.echo(&user_io, &mut work_path, &buff_box1);
        // }
        // &"文件内容" | &"cat" => {
        //     pipe_return_waring = operation1.cat(&user_io, &mut work_path, &buff_box1);
        // }
        // &"grep" | &"包含" | &"包括" | &"Select-String" | &"sls" => {
        //     pipe_return_waring = operation1.grep(&user_io, &mut work_path, &buff_box1);
        // }
        match pipe_return_waring {
            Ok(q) => {
                buff_box1 = Some(shell::BuffBox { buff_box: q });
            }
            Err(e) => {
                println!(
                    "命令执行错误，错误: \x1b[1;31m{}\x1b[0m, 后面的内容会连锁报错",
                    e
                );
            }
        }
    }

    fn ls(
        command: &String,
        operation1: &Operation,
        mut work_path: &mut PathBuf,
        buff_box1: &Option<shell::BuffBox>,
    ) -> Re {
        let re_folder: Regex = Regex::new(r"文件夹").unwrap();
        let re_xia: Regex = Regex::new(r"下").unwrap();
        let re_you: Regex = Regex::new(r"有").unwrap();
        if re_folder.is_match(command) && re_xia.is_match(command) && re_you.is_match(command) {
            let pipe_return_waring: Result<String, String> =
                operation1.ls(&vec!["ls"], &mut work_path, &buff_box1);
            return Re::Yes(pipe_return_waring);
        }
        Re::No
    }

    fn grep(
        command: &String,
        operation1: &Operation,
        _user_io: &Vec<&str>,
        mut work_path: &mut PathBuf,
        buff_box1: &Option<shell::BuffBox>,
    ) -> Re {
        let natural_grep: Regex = Regex::new(r"(?:包含|包括)").unwrap();
        let grep_files: Regex = Regex::new(r"^([^.]+)(\..*)?$").unwrap();
        let string: Regex = Regex::new("([^\"']+)").unwrap();
        match natural_grep.find(command) {
            Some(_) => match grep_files.find(command) {
                Some(files) => match string.find(command) {
                    Some(string) => {
                        let pipe_return_waring: Result<String, String> = operation1.grep(
                            &vec!["grep", files.as_str(), string.as_str()],
                            &mut work_path,
                            &buff_box1,
                        );
                        return Re::Yes(pipe_return_waring);
                    }
                    None => return Re::No,
                },
                None => return Re::No,
            },
            None => return Re::No,
        }
    }
}
