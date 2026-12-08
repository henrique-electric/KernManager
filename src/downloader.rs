use std::io::{Bytes, Write};

use reqwest::{Client, Response};

use crate::KMArgs;


async fn write_result(res: Response, _args: &KMArgs) {
    if res.status() == 404 {
        println!("Version {} not found on {}", _args.kernel_version, res.url());
        std::process::exit(1);
    }

    let mut file_name = String::from("linux-");
    file_name.push_str(_args.kernel_version.as_str());
    file_name.push_str(".tar.xz");

    let mut res_file = std::fs::File::create(file_name.as_str()).unwrap();

    let data = res.bytes().await.unwrap();
    res_file.write(data.iter().as_slice());

}
pub async fn download(_args: &KMArgs) {
    let major_version = _args.kernel_version.chars().nth(0);
    
    if major_version.is_some() {

        let mut base_url = String::from("https://cdn.kernel.org/pub/linux/kernel/v");

        base_url.push(major_version.unwrap());
        base_url.push_str(".x/linux-");
        base_url.push_str(_args.kernel_version.as_str());
        base_url.push_str(".tar.xz");

        let client = Client::new();
        println!("Downloading kernel {}", _args.kernel_version);
        let res = client.get(base_url).send().await;
        
        match res {
            Ok(resp) => write_result(resp, _args).await,
            Err(_) => panic!("Error with request")
        };
    }
}
