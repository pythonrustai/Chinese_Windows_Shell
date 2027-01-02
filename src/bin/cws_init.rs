use serde::{Deserialize, Serialize};
use serde_json;
use std::{env, env::args, fs, io, path::PathBuf, process};
use windows_registry::{self, Key};
use windows_result;

#[derive(Serialize, Deserialize)]
struct Config {
    path: String,
    language: String,
}

fn main() {
    let args: Vec<String> = args().collect();
    if args.len() == 1 {
        eprintln!("No args!\n无参数!");
        process::exit(1);
    }
    let exe_path: Result<PathBuf, std::io::Error> = env::current_exe();
    let files: PathBuf;
    match exe_path {
        Ok(path) => {
            files = match path.parent() {
                Some(parent) => parent.to_path_buf(),
                None => {
                    eprintln!("Error: Could not determine parent directory");
                    panic!(
                        "ENV PATH NOT FOUND! IT WILL PANIC! PLEASE INSTALL CWS AGAIN! \n未找到环境变量! 程序将会崩溃! 请重新安装CWS!\n"
                    );
                }
            };
        }
        Err(_) => {
            panic!(
                "ENV PATH NOT FOUND! IT WILL PANIC! PLEASE INSTALL CWS AGAIN! \n未找到环境变量! 程序将会崩溃! 请重新安装CWS!\n"
            );
        }
    }
    match args[1].as_str() {
        "init" => {
            init(&files);
        }
        "help" => {
            help(&files);
        }
        _ => {
            eprintln!("Invalid argument. Use 'init' to initialize.");
            std::process::exit(1);
        }
    }
}

fn init(files: &std::path::PathBuf) {
    match fs::metadata(&files.join("config")) {
        Ok(o) => {
            if o.is_file() {
                fs::remove_file(&files.join("config")).expect("ENV PATH NOT FOUND! IT WILL PANIC! PLEASE INSTALL CWS AGAIN! \n未找到环境变量! 程序将会崩溃! 请重新安装CWS!\n");
                fs::create_dir_all(&files.join("config")).expect("ENV PATH NOT FOUND! IT WILL PANIC! PLEASE INSTALL CWS AGAIN! \n未找到环境变量! 程序将会崩溃! 请重新安装CWS!\n");
            } else if o.is_dir(){
                fs::remove_dir_all(&files.join("config")).expect("ENV PATH NOT FOUND! IT WILL PANIC! PLEASE INSTALL CWS AGAIN! \n未找到环境变量! 程序将会崩溃! 请重新安装CWS!\n");
                fs::create_dir_all(&files.join("config")).expect("ENV PATH NOT FOUND! IT WILL PANIC! PLEASE INSTALL CWS AGAIN! \n未找到环境变量! 程序将会崩溃! 请重新安装CWS!\n");
            }
        } Err(e) => {
            if e.kind() == io::ErrorKind::NotFound {
                fs::create_dir_all(&files.join("config")).expect("ENV PATH NOT FOUND! IT WILL PANIC! PLEASE INSTALL CWS AGAIN! \n未找到环境变量! 程序将会崩溃! 请重新安装CWS!");
            }
        }
    }
    match fs::metadata(&files.join("config").join("help")) {
        Ok(k) => {
            if k.is_file() {
                fs::remove_file(&files.join("config").join("help")).expect("ENV PATH NOT FOUND! IT WILL PANIC! PLEASE INSTALL CWS AGAIN! \n未找到环境变量! 程序将会崩溃! 请重新安装CWS!\n");
                fs::create_dir_all(&files.join("config").join("help")).expect("ENV PATH NOT FOUND! IT WILL PANIC! PLEASE INSTALL CWS AGAIN! \n未找到环境变量! 程序将会崩溃! 请重新安装CWS!\n");
                new_help(&files.join("config"));
            } else if k.is_dir() {
                new_help(&files.join("config"));
            }
        }
        Err(e) => {
            if e.kind() == io::ErrorKind::NotFound {
                fs::create_dir_all(&files.join("config").join("help")).expect("ENV PATH NOT FOUND! IT WILL PANIC! PLEASE INSTALL CWS AGAIN! \n未找到环境变量! 程序将会崩溃! 请重新安装CWS!\n");
                new_help(&files.join("config"));
            }
        }
    }

    let key: Result<Key, windows_result::Error> =
        windows_registry::CURRENT_USER.create(r"Software\CWS_Shell\");
    match key {
        Ok(k) => {
            k.set_string("path", format!("{}\\cws.exe", files.display()).to_string()).expect("ENV PATH NOT FOUND! IT WILL PANIC! PLEASE INSTALL CWS AGAIN! \n未找到环境变量! 程序将会崩溃! 请重新安装CWS!\n");
            k.set_string("language", "cn").expect("ENV PATH NOT FOUND! IT WILL PANIC! PLEASE INSTALL CWS AGAIN! \n未找到环境变量! 程序将会崩溃! 请重新安装CWS!\n");
        }
        Err(_) => {
            panic!(
                "ENV PATH NOT FOUND! IT WILL PANIC! PLEASE INSTALL CWS AGAIN! \n未找到环境变量! 程序将会崩溃! 请重新安装CWS!"
            );
        }
    }
}

fn help(files: &std::path::PathBuf) {
    let config: String = fs::read_to_string(&files.join("config").join("config.json"))
    .expect("ENV PATH NOT FOUND! IT WILL PANIC! PLEASE INSTALL CWS AGAIN! \n未找到环境变量! 程序将会崩溃! 请重新安装CWS!");
    let config: Config = serde_json::from_reader(config.as_bytes()).expect("ENV PATH NOT FOUND! IT WILL PANIC! PLEASE INSTALL CWS AGAIN! \n未找到环境变量! 程序将会崩溃! 请重新安装CWS!\n");
    match config.language.as_str() {
        "cn" => {
            println!("{}\n\n\n{}", help_cn(), help_en());
        }
        "en" => {
            println!("{}\n\n\n{}", help_en(), help_cn());
        }
        _ => {
            panic!(
                "ENV PATH NOT FOUND! IT WILL PANIC! PLEASE INSTALL CWS AGAIN! \n未找到环境变量! 程序将会崩溃! 请重新安装CWS!\n"
            );
        }
    }
}
fn help_en() -> String {
    let cd: String = "\"cd\": \"Change the current working directory. Type \\\"cd\\\" or \\\"切换目录\\\", followed by a space and the target directory path.\"\n".to_string();
    let ls: String = "\"ls\": \"List the files and folders in the current directory. Type \\\"ls\\\", \\\"dir\\\", or \\\"目录下文件\\\". Items are printed in alphabetical order.\"\n".to_string();
    let pwd: String = "\"pwd\": \"Print the absolute path of the current working directory. Type \\\"pwd\\\", \\\"当前目录\\\", or \\\"当前路径\\\".\"\n".to_string();
    let echo: String = "\"echo\": \"Print text to the terminal. Type \\\"echo\\\" or \\\"打印\\\", followed by a space and the text to print.\"\n".to_string();
    let cp: String = "\"cp\": \"Copy a file. Type \\\"cp\\\", \\\"copy\\\", or \\\"复制\\\", followed by a space, the source file path, a space, and the destination path. Existing files with the same name may be overwritten.\"\n".to_string();
    let cat: String = "\"cat\": \"Print the contents of a file. Type \\\"cat\\\" or \\\"文件内容\\\", followed by a space and the file path.\"\n".to_string();
    let grep: String = "\"grep\": \"Search a file for text. Type \\\"grep\\\", \\\"包含\\\", \\\"包括\\\", \\\"Select-String\\\", or \\\"sls\\\", followed by a space, the file name, a space, and the text to find. Matching lines are printed.\"\n".to_string();
    let mkdir: String = "\"mkdir\": \"Create a directory. Type \\\"mkdir\\\", \\\"mk\\\", \\\"新建文件夹\\\", \\\"新文件夹\\\", or \\\"创建目录\\\", followed by a space and the directory path. Intermediate directories are created automatically.\"\n".to_string();
    let touch: String = "\"touch\": \"Create a file. Type \\\"touch\\\", \\\"New-Item\\\", \\\"ni\\\", \\\"新建文件\\\", \\\"新文件\\\", or \\\"创建文件\\\", followed by a space and the file path.\"\n".to_string();
    let rm: String = "\"rm\": \"Permanently delete a file or directory. Type \\\"rm\\\", \\\"del\\\", \\\"rmdir\\\", \\\"remove\\\", \\\"delete\\\", or \\\"删除\\\", followed by a space and the target path. The item is not moved to the Recycle Bin.\"\n".to_string();
    let help: String = "\"help\": \"Display help information.\"\n".to_string();
    let exit: String =
        "exit: Exit the terminal. Type \"exit\", \"quit\", or \"退出\".\n".to_string();
    let cws_init: String = "CWS_Shell internal configuration commands: enter \"cws_init\" or \"init\" to initialize the entire CWS_Shell software, enter \"help\" to display Chinese and English help information for all commands\n".to_string();
    format!(
        "{}{}{}{}{}{}{}{}{}{}{}{}{}",
        cd, ls, pwd, echo, cp, cat, grep, mkdir, touch, rm, help, exit, cws_init
    )
}

fn help_cn() -> String {
    let cd: String =
        "\"cd\": \"切换当前工作目录，输入\\\"cd\\\" 或 \\\"切换目录\\\" ，再空格，再输入路径。\"\n".to_string();
    let ls : String = "\"ls\": \"列出当前目录下的文件和文件夹，输入\\\"ls\\\" 或 \\\"目录下文件\\\" 或 \\\"dir\\\" 打印当前路径下的所有文件和文件夹\"\n".to_string();
    let pwd: String =
        "\"pwd\": \"显示当前工作目录的绝对路径，输入\\\"pwd\\\" 或 \\\"当前路径\\\" ，打印出当前路径。\"\n".to_string();
    let echo: String =
        "\"echo\": \"打印文本到终端，输入\\\"echo\\\" 或 \\\"打印文本\\\" ，再空格，再输入要打印的文本。\"\n"
            .to_string();
    let grep : String = "\"grep\": \"在文件中搜索指定的文本，输入\\\"grep\\\" 或 \\\"搜索文本\\\" ，再空格，再输入要搜索的文本，再空格，再输入文件名。\"\n".to_string();
    let mkdir: String =
        "\"mkdir\": \"创建一个新的目录，输入\\\"mkdir\\\" 或 \\\"创建目录\\\" ，再空格，再输入目录名。\"\n".to_string();
    let rm: String =
        "\"rm\": \"删除指定的文件或目录，输入\\\"rm\\\" 或 \\\"删除文件\\\" ，再空格，再输入要删除的文件或目录名。\"\n".to_string();
    let help: String = "\"help\": \"显示帮助信息\"\n".to_string();
    let exit: String = "\"exit\": \"退出终端，输入\\\"exit\\\"或\\\"退出\\\"。\"\n".to_string();
    let cws_init: String = "\"cws_init\": \"CWS_Shell 内部设置命令，输入\\\"cws_init\\\"，输入\\\"init\\\"，初始化整个CWS_Shell软件，输入\\\"help\\\"显示所有命令的中英文帮助信息\"\n".to_string();
    let string: String = format!(
        "{}{}{}{}{}{}{}{}{}{}",
        cd, ls, pwd, echo, grep, mkdir, rm, help, exit, cws_init
    );
    string
}

fn new_help(files: &std::path::PathBuf) -> () {

    match files.join("help").join("help_cn.json").try_exists() {
        Ok(true) => {
            let cn: String = help_cn();
            fs::write(&files.join("help").join("help_cn.json"), cn).expect("ENV PATH NOT FOUND! IT WILL PANIC! PLEASE INSTALL CWS AGAIN! \n未找到环境变量! 程序将会崩溃! 请重新安装CWS!\n");
            println!("help_cn.json newed!\nhelp_cn.json 创建成功!");
        }
        Ok(false) => {
            let cn: String = help_cn();
            fs::write(&files.join("help").join("help_cn.json"), cn).expect("ENV PATH NOT FOUND! IT WILL PANIC! PLEASE INSTALL CWS AGAIN! \n未找到环境变量! 程序将会崩溃! 请重新安装CWS!\n");
            println!("help_cn.json newed!\nhelp_cn.json 创建成功!");
        }
        Err(_) => {
            panic!(
                "ENV PATH NOT FOUND! IT WILL PANIC! PLEASE INSTALL CWS AGAIN! \n未找到环境变量! 程序将会崩溃! 请重新安装CWS!"
            );
        }
    }
    match files.join("help").join("help_en.json").try_exists() {
        Ok(true) => {
            let en: String = help_en();
            fs::write(&files.join("help").join("help_en.json"), en).expect("ENV PATH NOT FOUND! IT WILL PANIC! PLEASE INSTALL CWS AGAIN! \n未找到环境变量! 程序将会崩溃! 请重新安装CWS!\n");
            println!("help_en.json newed!\nhelp_en.json 创建成功!");
        }
        Ok(false) => {
            let en: String = help_en();
            fs::write(&files.join("help").join("help_en.json"), en).expect("ENV PATH NOT FOUND! IT WILL PANIC! PLEASE INSTALL CWS AGAIN! \n未找到环境变量! 程序将会崩溃! 请重新安装CWS!\n");
            println!("help_en.json newed!\nhelp_en.json 创建成功!");
        }
        Err(_) => {
            panic!(
                "ENV PATH NOT FOUND! IT WILL PANIC! PLEASE INSTALL CWS AGAIN! \n未找到环境变量! 程序将会崩溃! 请重新安装CWS!"
            );
        }
    }
}