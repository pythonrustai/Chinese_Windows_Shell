use serde::{Deserialize, Serialize};
use serde_json::from_str;
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::Command,
};

pub struct BuffBox {
    pub buff_box: String,
}

#[derive(Clone)]
pub struct Operation {
    pub home_path: PathBuf,
}

#[derive(Serialize, Deserialize)]
struct Config {
    path: String,
    language: String,
}

#[derive(Serialize, Deserialize)]
struct Help {
    cd: String,
    ls: String,
    pwd: String,
    echo: String,
    grep: String,
    mkdir: String,
    touch: String,
    rm: String,
    cp: String,
    help: String,
    exit: String,
    cat: String,
    cws_init: String,
}
impl Operation {
    //内置命令
    pub fn cd(&self, user_io: &Vec<&str>, work_path: &mut PathBuf, _buff_box: &Option<BuffBox>) {
        if user_io.len() == 1 {
            let mut temp: Result<String, env::VarError> = env::var("USERPROFILE");
            match &mut temp {
                Ok(_) => match env::set_current_dir(&self.home_path) {
                    Ok(_) => {
                        *work_path = env::home_dir().unwrap();
                    }
                    Err(q) => {
                        eprintln!("\x1b[1;31m切换目录失败：{}\x1b[0m", q);
                        return;
                    }
                },
                Err(_) => {
                    eprintln!("\x1b[1;31m切换目录失败：\x1b[0m");
                    return;
                }
            }
        } else {
            if user_io[1] == "~" {
                let mut temp: Result<String, env::VarError> = env::var("USERPROFILE");
                match &mut temp {
                    Ok(_) => match env::set_current_dir(&self.home_path) {
                        Ok(_) => {
                            *work_path = env::home_dir().unwrap();
                        }
                        Err(q) => {
                            eprintln!("\x1b[1;31m切换目录失败：{}\x1b[0m", q);
                            return;
                        }
                    },
                    Err(_) => {
                        eprintln!("\x1b[1;31m切换目录失败：\x1b[0m");
                        return;
                    }
                }
            } else {
                let full_path = user_io[1..].join(" ");
                match env::set_current_dir(Path::new(&full_path)) {
                    Ok(_) => {
                        *work_path = PathBuf::from(user_io[1..].join(" "));
                    }
                    Err(q) => {
                        eprintln!("\x1b[1;31m切换目录失败：{}\x1b[0m", q);
                        return;
                    }
                }
            }
        }
    }

    pub fn cp(&self, user_io: &Vec<&str>, _work_path: &mut PathBuf, _buff_box: &Option<BuffBox>) {
        if user_io.len() < 3 {
            eprintln!("\x1b[1;31m命令\"{}\"无效!\x1b[0m", user_io[0].to_string());
            return;
        }
        if Path::new(user_io[1]).is_dir() {
            eprintln!(
                "\x1b[1;31m你的复制对象\"{}\"是一个文件夹\x1b[0m",
                user_io[1].to_string()
            );
            return;
        }
        match fs::copy(user_io[1].to_string(), user_io[2].to_string()) {
            Ok(_) => {
                println!(
                    "\x1b[1;32m{}已保存在{}",
                    user_io[1].to_string(),
                    user_io[2].to_string()
                )
            }
            Err(_) => {
                eprintln!("\x1b[1;31m无法复制{}", user_io[1].to_string());
                return;
            }
        }
    }

    pub fn rm(&self, user_io: &Vec<&str>, _work_path: &mut PathBuf, _buff_box: &Option<BuffBox>) {
        if user_io.len() < 2 {
            eprintln!("\x1b[1;31m命令\"{}\"无效!\x1b[0m", user_io[0].to_string());
            return;
        }
        println!("\x1b[1;31m您确定要删除{}吗?(Y/n)", user_io[1].to_string());
        let mut temp = String::new();
        io::stdin().read_line(&mut temp).expect("");
        if temp.trim() == "Y" || temp.trim() == "y" {
            let mut temp1: bool = true;
            if Path::is_dir(Path::new(user_io[1])) {
                match fs::remove_dir_all(user_io[1]) {
                    Ok(_) => {}
                    Err(_) => {
                        eprintln!(
                            "\x1b[1;31m文件夹\"{}\"无法删除!\x1b[0m",
                            user_io[1].to_string()
                        );
                        temp1 = false;
                    }
                }
                if temp1 {
                    println!(
                        "\x1b[1;32m成功删除文件夹\"{}\",祝你好运!\x1b[0m",
                        user_io[1].to_string()
                    );
                }
            } else if Path::is_file(Path::new(user_io[1])) {
                match fs::remove_file(user_io[1]) {
                    Ok(_) => {}
                    Err(_) => {
                        println!("文件\"{}\"", user_io[1].to_string());
                        temp1 = false;
                    }
                }
                if temp1 {
                    println!("成功删除文件\"{}\",祝你好运!", user_io[1].to_string());
                }
            } else {
                println!("\"{}\" 不存在或无法访问", user_io[1]);
            }
        }
    }

    pub fn mkdir(
        &self,
        user_io: &Vec<&str>,
        _work_path: &mut PathBuf,
        _buff_box: &Option<BuffBox>,
    ) {
        if user_io.len() < 2 {
            println!("命令\"{}\"无效!", user_io[0]);
            return;
        }
        for i in 1..user_io.len() {
            match fs::create_dir_all(user_io[i]) {
                Ok(_) => {
                    if user_io[i].contains("\\") {
                        println!("嵌套文件夹\"{}\"", user_io[i].to_string());
                    }
                    println!("文件夹\"{}\"创建成功", user_io[i].to_string());
                }
                Err(_) => {
                    eprintln!(
                        "\x1b[1;31m文件夹\"{}\"创建失败\x1b[0m",
                        user_io[i].to_string()
                    );
                    return;
                }
            }
        }
    }

    pub fn touch(
        &self,
        user_io: &Vec<&str>,
        _work_path: &mut PathBuf,
        _buff_box: &Option<BuffBox>,
    ) {
        if user_io.len() < 2 {
            eprintln!("\x1b[1;31m命令\"{}\"无效!\x1b[0m", user_io[0]);
            return;
        }
        if user_io[0] == "touch" || user_io[0] == "新建文件" || user_io[0] == "ni" {
            if let Ok(meta) = fs::metadata(user_io[1..].join(" ")) {
                if meta.is_file() {
                    println!(
                        "A file with the same name exists in the folder. Operation cancelled! \n文件夹下存在同名文件, 操作取消! "
                    );
                    return;
                }
            }
            match fs::File::create(user_io[1..].join(" ")) {
                Ok(_) => {
                    println!("文件\"{}\"创建成功", user_io[1..].join(" ").to_string());
                }
                Err(_) => {
                    println!("文件\"{}\"无法创建", user_io[1..].join(" ").to_string());
                    return;
                }
            }
        }
        if user_io.len() == 4 {
            if user_io[0] == "type" && user_io[1] == "nul" && user_io[2] == ">" {
                if let Ok(meta) = fs::metadata(user_io[1..].join(" ")) {
                    if meta.is_file() {
                        println!(
                            "A file with the same name exists in the folder. Operation cancelled! \n文件夹下存在同名文件, 操作取消! "
                        );
                        return;
                    }
                }
                let temp = fs::File::create(user_io[3..].join(" ").to_string());
                match &temp {
                    Ok(_) => {
                        println!("文件\"{}\"创建成功", user_io[3..].join(" ").to_string());
                    }
                    Err(_) => {
                        println!("文件\"{}\"无法创建", user_io[3..].join(" ").to_string());
                        return;
                    }
                }
            }
        }
    }

    //外部命令

    pub fn pwd(
        &self,
        _user_io: &Vec<&str>,
        _work_path: &mut PathBuf,
        _buff_box: &Option<BuffBox>,
    ) -> Result<String, String> {
        let pwd = env::current_dir();
        match pwd {
            Ok(pwd) => {
                println!("{}", pwd.display());
                Ok(pwd.display().to_string())
            }
            Err(_) => {
                eprintln!("\x1b[1;31m无法获取当前目录\x1b[0m");
                Err("无法获取当前目录".to_string())
            }
        }
    }

    pub fn ls(
        &self,
        _user_io: &Vec<&str>,
        _work_path: &mut PathBuf,
        _buff_box: &Option<BuffBox>,
    ) -> Result<String, String> {
        let ls = fs::read_dir(".");
        let mut w: String;
        let mut temp: String = String::new();
        match ls {
            Ok(e) => {
                println!("---------------文件夹下文件---------------");
                for i in e {
                    match i {
                        Ok(e) => {
                            println!("{}", e.path().display());
                            w = e.path().display().to_string();
                            let str_t: &str = &w.clone();
                            temp.push_str(str_t);
                            temp.push_str("\n");
                            temp.to_string();
                        }
                        Err(_) => {
                            eprintln!("\x1b[1;31m无法读取文件夹，请检查权限和路径\x1b[0m");
                            return Err("无法读取文件夹，请检查权限和路径".to_string());
                        }
                    }
                }
                Ok(temp)
            }
            Err(_) => {
                eprintln!("\x1b[1;31m无法读取文件夹，请检查权限和路径\x1b[0m");
                Err("无法读取文件夹，请检查权限和路径".to_string())
            }
        }
    }

    pub fn echo(
        &self,
        user_io: &Vec<&str>,
        _work_path: &mut PathBuf,
        buff_box: &Option<BuffBox>,
    ) -> Result<String, String> {
        if user_io.len() < 2 {
            match buff_box {
                Some(q) => {
                    println!("{}", q.buff_box.to_string());
                    return Ok(q.buff_box.to_string());
                }
                None => {
                    eprintln!("命令\"{}\"无效!", user_io[0].to_string());
                    return Err("命令\"echo\"无效!".to_string());
                }
            }
        }
        let temp: String = user_io[1..].join(" ");
        println!("{}", temp);
        Ok(temp)
    }

    pub fn cat(
        &self,
        user_io: &Vec<&str>,
        _work_path: &mut PathBuf,
        buff_box: &Option<BuffBox>,
    ) -> Result<String, String> {
        let mut files_temp: String = String::new();
        if user_io.len() < 2 {
            match buff_box {
                Some(q) => {
                    let file = fs::read_to_string(Path::new(&q.buff_box));
                    match file {
                        Ok(q) => {
                            println!("{}", q);
                            return Ok(q);
                        }
                        Err(q) => {
                            eprintln!("\x1b[1;31m\"{}\"无法打开\x1b[0m", q.to_string());
                            return Err("无法打开指定文件".to_string());
                        }
                    }
                }
                None => {
                    println!("命令\"{}\"无效!", user_io[0].to_string());
                    return Err(String::from("命令\"cat\"无效!"));
                }
            }
        }
        for i in &user_io[1..] {
            files_temp.push_str(*i);
        }
        if Path::new(&files_temp).is_file() {
            let q = fs::read_to_string(&files_temp);
            match &q {
                Ok(q) => {
                    println!("{}", q);
                    Ok(String::from(q))
                }
                Err(_) => {
                    eprintln!("\x1b[1;31m\"{}\"无法打开\x1b[0m", files_temp);
                    Err("无法打开指定文件".to_string())
                }
            }
        } else {
            Err("无法打开指定文件".to_string())
        }
    }

    pub fn grep(
        &self,
        user_io: &Vec<&str>,
        _work_path: &mut PathBuf,
        buff_box: &Option<BuffBox>,
    ) -> Result<String, String> {
        // fn n(user_io : &Vec<&str>, _work_path: &mut PathBuf) -> Result<String, String> {
        // }
        if user_io.len() <= 2 {
            match buff_box {
                Some(q) => {
                    if user_io.len() < 2 {
                        eprintln!("\x1b[1;31m命令\"{}\"无效!\x1b[0m", user_io[0].to_string());
                        return Err("命令\"grep\"无效!".to_string());
                    }
                    let mut u = user_io.clone();
                    u.insert(1, q.buff_box.as_str());
                    let mut back: String = String::new();
                    let temp: String = user_io[1].to_string();
                    let files_vec: Vec<String> = q
                        .buff_box
                        .split("\n")
                        .map(|files_vec| files_vec.to_string())
                        .collect();
                    println!("\ngrep执行结果: \n");
                    for i in &files_vec {
                        if i.contains(temp.as_str()) {
                            back.push_str(i);
                            back.push_str("\n");
                        }
                    }
                    if back == String::new() {
                        eprintln!("\x1b[1;31m没有找到\"{}\"\x1b[0m", user_io[1].to_string());
                        Err("没有找到你指定的文字！".to_string())
                    } else {
                        println!("{}", back);
                        Ok(back.to_string())
                    }
                }
                None => {
                    eprintln!("\x1b[0m命令无效\"{}\"!\x1b[0m", user_io[0].to_string());
                    return Err("命令\"grep\"无效".to_string());
                }
            }
        } else {
            let mut back: String = String::new();
            let temp: String = user_io[1].to_string();
            let files: String;
            match fs::read_to_string(&temp) {
                Ok(q) => {
                    files = q;
                    let files_vec: Vec<String> = files
                        .split("\n")
                        .map(|files_vec| files_vec.to_string())
                        .collect();
                    for i in &files_vec {
                        if i.contains(&user_io[2].to_string()) {
                            back.push_str(i);
                            back.push_str("\n");
                        }
                    }
                    if back == String::new() {
                        eprintln!("\x1b[1;31m没有找到\"{}\"\x1b[0m", user_io[1].to_string());
                        Err("没有找到你指定的文字！".to_string())
                    } else {
                        println!("{}", back);
                        Ok(back.to_string())
                    }
                }
                Err(_) => {
                    eprintln!("\x1b[1;31m没有找到\"{}\"\x1b[0m", user_io[1].to_string());
                    Err("没有找到你指定的文件！".to_string())
                }
            }
        }
    }

    pub fn help(&self, user_io: &Vec<&str>) {
        if user_io.len() == 1 {
            println!("No Args!\n无参数! ");
        } else {
            let exe_path: Result<PathBuf, std::io::Error> = env::current_exe();
            let files: PathBuf;
            match exe_path {
                Ok(path) => {
                    files = match path.parent() {
                        Some(parent) => parent.to_path_buf(),
                        None => {
                            eprintln!(
                                "Error: Missing Env! Please run `cws_init init`! \n错误: 环境变量缺失! 请运行`cws_init init`"
                            );
                            return;
                        }
                    };
                }
                Err(_) => {
                    eprintln!(
                        "ENV PATH NOT FOUND! IT WILL PANIC! PLEASE INSTALL CWS AGAIN! \n未找到环境变量! 程序将会崩溃! 请重新安装CWS!"
                    );
                    return;
                }
            }
            let config = fs::read_to_string(&files.join("config").join("config").join("config.json"));
            let json_string: String;
            match config {
                Ok(o) => {
                    json_string = o;
                }
                Err(e) => {
                    eprintln!(
                        "Missing Env! Please run `cws_init init`! \n环境变量缺失! 请运行`cws_init init`!\n{} ",
                        e
                    );
                    return;
                }
            }
            let config: Result<Config, serde_json::Error> = from_str(&json_string.as_str());
            match config {
                Ok(k) => {
                    println!("{}", print_help(k, files, user_io))
                }
                Err(e) => {
                    eprintln!(
                        "Json Files corrupted! Please install CWS_Shell again! \n Json 文件损坏! 请重新安装`CWS_Shell`!\n {}",
                        e
                    );
                    return;
                }
            }
        }
        fn print_help(config: Config, files: PathBuf, user_io: &Vec<&str>) -> String {
            let path: PathBuf;
            match config.language.as_str() {
                "cn" => {
                    path = files.join("config").join("help").join("help_cn.json");
                }
                "en" => {
                    path = files.join("config").join("help").join("help_en.json");
                }
                _ => {
                    eprintln!("Json Mistake, Language to cn");
                    path = files.join("config").join("help").join("help_cn.json");
                }
            }
            let str1: Result<String, io::Error> = fs::read_to_string(path);
            let string: String;
            match str1 {
                Ok(o) => {
                    string = o;
                }
                Err(e) => {
                    println!("No have help files!\n无帮助文件!\n{}", e);
                    return String::new();
                }
            }
            let help: Result<Help, serde_json::Error> = from_str(&string);
            match help {
                Ok(o) => match &user_io[1] {
                    &"切换目录" | &"cd" => return o.cd,
                    &"目录下文件" | &"ls" | &"dir" => {
                        return o.ls;
                    }
                    &"退出" | &"exit" | &"quit" => {
                        return o.exit;
                    }
                    &"当前目录" | &"pwd" => {
                        return o.pwd;
                    }
                    &"echo" | &"打印" | &"print" | &"printf" | &"println" | &"println!" => {
                        return o.echo;
                    }
                    &"文件内容" | &"cat" => {
                        return o.cat;
                    }
                    &"grep" | &"包含" | &"包括" | &"Select-String" | &"sls" => {
                        return o.grep;
                    }
                    &"复制" | &"cp" | &"copy" => {
                        return o.cp;
                    }
                    &"rm" | &"删除" | &"rmdir" | &"remove" | &"del" | &"delete" => {
                        return o.rm;
                    }
                    &"mkdir" | &"mk" | &"新建文件夹" | &"新文件夹" | &"创建目录" => {
                        return o.mkdir;
                    }
                    &"touch" | &"New-Item" | &"ni" | &"新建文件" | &"新文件" | &"创建文件"
                    | &"type" => {
                        return o.touch;
                    }
                    _ => {
                        eprintln!("No find your command!\n无法找到你指定的命令! ");
                        return String::new();
                    }
                },
                Err(e) => {
                    eprintln!(
                        "Json Missing! Please install CWS_Shell again!\nJson损坏! 请重新安装CWS_Shell!\n{}",
                        e
                    );
                    return String::new();
                }
            }
        }
    }
    //外部命令
    pub fn xcmd(&self, input: &String) {
        if let Err(cmd_err) = Command::new("cmd").args(["/c", input.as_str()]).spawn() {
            println!("\x1b[1;31m{}\x1b[0m", cmd_err);
        }
    }
    pub fn xpowershell(&self, input: &String) {
        if let Err(cmd_err) = Command::new("powershell")
            .args(["-Command", input.as_str()])
            .spawn()
        {
            println!("\x1b[1;31m{}\x1b[0m", cmd_err);
        }
    }
    //Shell命令
    pub fn cws_init(&self, user_io: &Vec<&str>) {
        let exe_path: Result<PathBuf, std::io::Error> = env::current_exe();
        let files: PathBuf;
        match exe_path {
            Ok(path) => {
                files = match path.parent() {
                    Some(parent) => parent.to_path_buf(),
                    None => {
                        eprintln!("Error: Could not determine parent directory");
                        panic!(
                            "ENV PATH NOT FOUND! IT WILL PANIC! PLEASE INSTALL CWS AGAIN! \n未找到环境变量! 程序将会崩溃! 请重新安装CWS!"
                        );
                    }
                };
            }
            Err(_) => {
                panic!(
                    "ENV PATH NOT FOUND! IT WILL PANIC! PLEASE INSTALL CWS AGAIN! \n未找到环境变量! 程序将会崩溃! 请重新安装CWS!"
                );
            }
        }
        if user_io.len() == 1 {
            eprint!("No Args!\n无参数! ")
        } else {
            let _ = Command::new(files.join("cws_init.exe"))
                .arg(user_io[1])
                .status();
        }
    }
}
