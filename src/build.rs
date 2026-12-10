use crate::KMArgs;
use std::{os::linux, process::Command};

pub fn set_files_and_build(_args: &KMArgs) {
   let mut linux_tarball = String::from("linux-");
   linux_tarball.push_str(_args.kernel_version.as_str());
   linux_tarball.push_str(".tar.xz");

   let mut linux_dir = String::from("linux-");
   linux_dir.push_str(_args.kernel_version.as_str());

   let mut config_file_dst = String::from(&linux_dir);
   config_file_dst.push_str("/build/.config");
    
   let mut build_path = String::from(&linux_dir);
   build_path.push_str("/build");
    
   if std::fs::exists(linux_dir.as_str()).unwrap() == false{

    // Unzip the tarball, considering that it is on the current directory
        Command::new("tar")
                .arg("-xf")
                .arg(linux_tarball.as_str()).status();
   }

    Command::new("mkdir")
        .arg("-p")
        .arg(build_path).status();

    
    // Copy the config file
    Command::new("cp")
        .arg(_args.config.as_str())
        .arg(config_file_dst).status();


    // Build the kernel
    Command::new("make")
        .arg("-C")
        .arg(linux_dir)
        .arg("O=build")
        .arg("-j")
        .arg(_args.jobs.to_string()).status();
}

