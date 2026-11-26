use serde::Deserialize;
use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::fs;
use std::process::{Command, Stdio};

#[derive(Deserialize, Debug)]
struct Settings {
    input: Input,
    inout: Inout,
    output: Output,
}

#[derive(Deserialize, Debug)]
struct Input {
    #[serde(rename = "type")]
    input_type: String,
    json: Option<String>,
}

#[derive(Deserialize, Debug)]
struct Inout {
    plan: String,
}

#[derive(Deserialize, Debug)]
struct Output {
    expect: HashMap<String, String>,
}

impl Settings {
    fn from_toml_file(path: &str) -> Result<Self, Box<dyn Error>> {
        let contents = fs::read_to_string(path)?;
        let settings: Settings = toml::from_str(&contents)?;
        Ok(settings)
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let settings = Settings::from_toml_file("config.toml")?;

    let url = env::var("URL").map_err(|_| "URL environment variable not found")?;

    let plan_exec = match settings.inout.plan.as_str() {
        "xh2jq" => "xh2jq",
        "curl" => "curl",
        "curl2jq" => "curl2jq",
        "xh" => "xh",
        "debug" => "debug",
        _ => panic!("Unknown plan"),
    };

    println!("URL: {}", url);
    println!("Input Type: {}", settings.input.input_type);
    println!("Plan: {}", settings.inout.plan);
    println!("Plan Executable: {}", plan_exec);

    if let Some(json) = &settings.input.json {
        println!("JSON:\n{}", json);
    }

    print!("Expected Output: ");
    for (key, value) in &settings.output.expect {
        print!("{}={}, ", key, value);
    }
    println!();

    // match settings.inout.plan.as_str() {
    //     "xh2jq" => {
    //         let mut cmd = Command::new("xh");
    //         cmd.arg(&url);
    //         cmd.arg("--method");
    //         cmd.arg(&settings.input.input_type);

    //         if let Some(json) = &settings.input.json {
    //             cmd.arg("--json");
    //             cmd.arg(json);
    //         }

    //         let output = cmd.stdout(Stdio::piped()).spawn()?.wait_with_output()?;
    //         let xh_output = String::from_utf8(output.stdout)?;

    //         let mut jq_cmd = Command::new("jq");
    //         jq_cmd.arg(".");
    //         jq_cmd.stdin(Stdio::from(xh_output.as_bytes().to_vec()));
    //         jq_cmd.stdout(Stdio::piped());
    //         let jq_output = jq_cmd.spawn()?.wait_with_output()?;

    //         println!("xh2jq output:\n{}", String::from_utf8(jq_output.stdout)?);
    //     }
    //     "curl" => {
    //         let mut cmd = Command::new("curl");
    //         cmd.arg("-X");
    //         cmd.arg(&settings.input.input_type);
    //         cmd.arg(&url);

    //         if let Some(json) = &settings.input.json {
    //             cmd.arg("-d");
    //             cmd.arg(json);
    //         }
    //         let output = cmd.stdout(Stdio::piped()).spawn()?.wait_with_output()?;
    //         println!("curl output:\n{}", String::from_utf8(output.stdout)?);
    //     }
    //     _ => println!("No action for plan: {}", settings.inout.plan),
    // }

    Ok(())
}
