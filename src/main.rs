use std::env::args;

pub mod downloader;

use clap::Parser;

use crate::downloader::download;

struct Version {
    major: i8,
    minor: i8,
    
}


struct CliIO {
    stdin: std::io::Stdin,
}

#[derive(Debug)]
struct KernelInfo {
   release_version: String,
}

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
    #[arg(short, default_value_t = String::from("0.0.0"))]
    kernel_version: String,
}

#[tokio::main]
async fn main() {
    let _args = KMArgs::parse();

    if _args.download {
        download(_args).await;
    }
}
