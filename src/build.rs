use crate::KMArgs;

use std::process::Command;

fn set_files(_args: &KMArgs) {
   let mut linux_tarball = String::from("linux-");
   linux_tarball.push_str(_args.kernel_version.as_str());
   linux_tarball.push_str(".tar.xz");

   let mut linux_dir = String::from("linux-");
   linux_dir.push_str(_args.kernel_version.as_str());

   let mut config_file_dst = String::from(linux_dir);
   config_file_dst.push_str("/.config");

    // Unzip the tarball, considering that it is on the current directory
   Command::new("tar")
        .arg("-xf")
        .arg(linux_tarball.as_str());
        
    Command::new("cp")
        .arg(_args.config.as_str())
        .arg(config_file_dst);
}

// TODO
pub fn build(_args: &KMArgs) {
}
