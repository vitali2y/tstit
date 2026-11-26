use argh::FromArgs;
use std::path::PathBuf;
use std::{fs, io};

#[derive(FromArgs, PartialEq, Debug)]
/// Program to collect and output .tst files
// struct Args {
//     /// path to search for .tst files
//     #[argh(option, short = 'p')]
//     paths: Vec<PathBuf>,
// }
struct Args {
    #[argh(positional)]
    paths: Vec<PathBuf>,
}

fn main() -> Result<(), io::Error> {
    let args: Args = argh::from_env();

    let mut tst_files: Vec<PathBuf> = Vec::new();

    for path in args.paths {
        collect_tst_files(path, &mut tst_files)?;
    }

    for file_path in tst_files {
        println!("File: {}", file_path.display());
        // let content = fs::read_to_string(file_path)?;
        // println!("{}", content);
        // println!("---");
    }

    Ok(())
}

fn collect_tst_files(path: PathBuf, tst_files: &mut Vec<PathBuf>) -> Result<(), io::Error> {
    if path.is_file() {
        if let Some(ext) = path.extension() {
            if ext == "tst" {
                tst_files.push(path);
            }
        }
    } else if path.is_dir() {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let path = entry.path();
            collect_tst_files(path, tst_files)?;
        }
    }
    Ok(())
}

// use argh::FromArgs;
// use std::path::PathBuf;

// #[derive(FromArgs, PartialEq, Debug)]
// /// Collect *.tst files and output them
// struct Args {
//     #[argh(positional)]
//     files: Vec<PathBuf>,
// }

// fn main() {
//     let args: Args = argh::from_env();

//     for file in args.files {
//         println!("{}", file.display());
//     }
// }
