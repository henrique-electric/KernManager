use std::env::args;

use clap::Parser;
use crate::{build::{set_files_and_build}, downloader::download};

use make_config::create_config;

pub mod downloader;
pub mod build;
pub mod make_config;
pub mod commands;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct KMArgs {

    /// Build a kernel
    #[arg(short, long)]
    build: bool,
    
    /// Download a new kernel version
    #[arg(short, long)]
    download: bool,
    
    /// The kernel version to perform the operation
    #[arg(short, default_value_t = String::new())]
    kernel_version: String,
    
    /// The config file to use when invoing the build option
    #[arg(short, long, default_value_t = String::new())]
    config: String,
   
    /// Create a new config for a given kernel version
    #[arg(short = 'm', long = "make-config", default_value_t = false)]
    make_config: bool,
    
    /// Remove the downloaded kernel tar zip and source tree after create config
    #[arg(short = 'd', long = "clean-work", default_value_t = false)]
    clean_work: bool,

    /// How many jobs to use when building
    #[arg(short= 'j', long, default_value_t = 1)]
    jobs: i8
}

#[tokio::main]
async fn main() {
    let _args = KMArgs::parse();

    if _args.download && _args.build == false {
        download(&_args).await;
        println!("Kernel {} just got installed :)", _args.kernel_version);
        std::process::exit(0);
    }

    if _args.build && _args.download == false && _args.config.is_empty() == false {
        set_files_and_build(&_args);
        println!("New config saved");
        std::process::exit(0);
    }

    if _args.make_config && _args.kernel_version.is_empty() == false && _args.download == false && _args.build == false {
        create_config(&_args).await;
        println!("Created the new config :)");
        std::process::exit(0);
    }
}
