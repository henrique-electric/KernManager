use std::{env::args, os::linux};

use crate::{KMArgs, commands::{get_linux_dir, get_linux_tar, unzip}, downloader};


use std::process::Command;

pub async fn create_config(_args: &KMArgs) {
    
    if std::fs::exists(get_linux_dir(_args).as_str()).unwrap() == false {
        downloader::download(_args).await; // Download the kernel to create the config
        unzip(_args);
    }

    let linux_dir = get_linux_dir(_args);

    Command::new("make")
        .arg("-C")
        .arg(linux_dir.as_str())
        .arg("menuconfig").status();
    
    
    let mut config_file = String::from(&linux_dir);
    config_file.push_str(".config");
    

    let mut dst_config_file = String::from(_args.kernel_version.as_str());
    dst_config_file.push_str("-config");

    Command::new("mv")
        .arg(config_file)
        .arg(dst_config_file.as_str()).status();
    
    if _args.clean_work {

        Command::new("rm")
             .arg("-rf")
             .arg(linux_dir.as_str()).status();

        Command::new("rm")
             .arg(get_linux_tar(_args).as_str()).status();
    }
}
