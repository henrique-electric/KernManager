use crate::KMArgs;
use std::{os::linux, process::Command};


pub fn unzip(_args: &KMArgs) {

    let mut linux_file = String::from("linux-");
    linux_file.push_str(_args.kernel_version.as_str());
    linux_file.push_str(".tar.xz");

    Command::new("tar")
        .arg("xvf")
        .arg(linux_file.as_str()).status();
}

pub fn get_linux_dir(_args: &KMArgs) -> String {
   let mut directory = String::from("linux-");
   directory.push_str(_args.kernel_version.as_str());
   directory.push_str("/");

   directory
}

pub fn get_linux_tar(_args: &KMArgs) -> String {
    let mut tar = String::from("linux-");
    tar.push_str(_args.kernel_version.as_str());
    tar.push_str(".tar.xz");

    tar
}
