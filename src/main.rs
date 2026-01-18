use gs1_reader::decode_gs1_from_file;
use std::{env, process};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <image_path>", args[0]);
        std::process::exit(1);
    }

    let image_path = &args[1];
    println!("Reading image: {}", image_path);

    println!("--- Decode Result ---");

    // println!("{}", std::path::Path::new(image_path).exists());

    match decode_gs1_from_file(image_path) {
        Ok(result) => {
            println!("Result: OK");
            println!("Format: {}", result.format);
            println!("Data:   {}", result.text);
            
            if !result.metadata.is_empty() {
                println!("Metadata:");
                for (k, v) in result.metadata {
                    println!("  {}: {}", k, v);
                }
            }
        },
        Err(e) => {
            println!("Result: ERROR");
            eprintln!("Description: {:#}", e);
            process::exit(2);
        }
    }
}