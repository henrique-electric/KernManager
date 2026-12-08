use std::env::args;

use clap::Parser;
use crate::downloader::download;

pub mod downloader;
pub mod build;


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
    config: String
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
        
    }
}
