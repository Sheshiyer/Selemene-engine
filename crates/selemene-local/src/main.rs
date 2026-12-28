//! `selemene`: run the Selemene Rust engines on this machine.

use selemene_local::{
    ephemeris::{self, EphemerisStatus},
    inputs::COMMON_NOTE,
    mcp::{self, SelemeneServer},
    LocalEngines, DEFAULT_LEVEL, MAX_LEVEL,
};
use serde_json::{json, Value};
use std::io::Read;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

const USAGE: &str = "\
selemene: Selemene engines on your own machine. No key, no server, nothing stored.

Usage:
  selemene engines [--json]
      List the engines and the input fields each one reads.
  selemene calc <engine> --input <file|->
      Calculate one engine. Prints the JSON that the hosted
      POST /api/v1/engines/<engine>/calculate returns for the same body.
      Use - to read the body from standard input.
  selemene mcp
      Serve two tools (list_engines, calculate) to an MCP client over stdio.

Options:
  --ephe-path <dir>   Folder holding the Swiss Ephemeris data files (*.se1).
                      Default: SELEMENE_EPHE_PATH, then data/ephemeris beside
                      this binary.
  --level <0-5>       Level to run as (default 5). The hosted API takes this
                      from the key; it gates some engines and shapes some
                      results.
  --pretty            Indent the JSON output.
  -h, --help          Show this text.
  -V, --version       Show the version.

Exit status: 0 on success, 1 when a calculation is refused or fails (the
reason is printed as JSON on standard error), 2 for a usage error.
";

/// Parsed command line.
struct Args {
    command: String,
    engine: Option<String>,
    input: Option<String>,
    ephe_path: Option<PathBuf>,
    level: u8,
    json: bool,
    pretty: bool,
}

/// What the command line asked for.
enum Parsed {
    Run(Args),
    Help,
    Version,
}

fn parse(mut raw: impl Iterator<Item = String>) -> Result<Parsed, String> {
    let mut args = Args {
        command: String::new(),
        engine: None,
        input: None,
        ephe_path: None,
        level: DEFAULT_LEVEL,
        json: false,
        pretty: false,
    };
    let mut positional = Vec::new();
    while let Some(arg) = raw.next() {
        // `--name=value` and `--name value` are both accepted.
        let (name, inline) = match arg.split_once('=') {
            Some((name, value)) if name.starts_with("--") => {
                (name.to_string(), Some(value.to_string()))
            }
            _ => (arg.clone(), None),
        };
        let value = |raw: &mut dyn Iterator<Item = String>| {
            inline
                .clone()
                .or_else(|| raw.next())
                .ok_or_else(|| format!("{name} needs a value"))
        };
        match name.as_str() {
            "-h" | "--help" => return Ok(Parsed::Help),
            "-V" | "--version" => return Ok(Parsed::Version),
            "--json" => args.json = true,
            "--pretty" => args.pretty = true,
            "--input" | "-i" => args.input = Some(value(&mut raw)?),
            "--ephe-path" => args.ephe_path = Some(PathBuf::from(value(&mut raw)?)),
            "--level" => {
                let text = value(&mut raw)?;
                args.level = text
                    .parse::<u8>()
                    .ok()
                    .filter(|level| *level <= MAX_LEVEL)
                    .ok_or_else(|| {
                        format!("--level must be a whole number from 0 to {MAX_LEVEL}, got {text}")
                    })?;
            }
            "-" => positional.push(arg),
            other if other.starts_with('-') => return Err(format!("unknown option {other}")),
            _ => positional.push(arg),
        }
    }
    let mut positional = positional.into_iter();
    args.command = positional.next().ok_or("no command given")?;
    match args.command.as_str() {
        "engines" | "mcp" => {}
        "calc" => {
            args.engine = Some(positional.next().ok_or("calc needs an engine id")?);
            if args.input.is_none() {
                return Err("calc needs --input <file|->".to_string());
            }
        }
        other => return Err(format!("unknown command {other}")),
    }
    if let Some(extra) = positional.next() {
        return Err(format!("unexpected argument {extra}"));
    }
    Ok(Parsed::Run(args))
}

fn print_json(value: &Value, pretty: bool) {
    let text = if pretty {
        serde_json::to_string_pretty(value)
    } else {
        serde_json::to_string(value)
    };
    println!("{}", text.unwrap_or_default());
}

fn list_engines(engines: &LocalEngines, ephemeris: &EphemerisStatus, args: &Args) {
    let list = engines.list();
    if args.json {
        print_json(
            &json!({ "engines": list, "input_shape": COMMON_NOTE, "ephemeris": ephemeris }),
            args.pretty,
        );
        return;
    }
    println!("{}\n", ephemeris.describe());
    println!("{COMMON_NOTE}\n");
    for engine in &list {
        println!(
            "{}  ({}, level {}+)",
            engine.id, engine.name, engine.required_level
        );
        let inputs = &engine.inputs;
        if inputs.required.is_empty() {
            println!("  required: nothing");
        }
        for field in &inputs.required {
            println!("  required: {field}");
        }
        for field in &inputs.optional {
            println!("  optional: {field}");
        }
        for option in &inputs.options {
            println!("  options.{}: {}", option.name, option.about);
        }
        if !inputs.note.is_empty() {
            println!("  note: {}", inputs.note);
        }
        println!();
    }
}

fn read_body(source: &str) -> Result<Value, String> {
    let text = if source == "-" {
        let mut text = String::new();
        std::io::stdin()
            .read_to_string(&mut text)
            .map_err(|error| format!("could not read standard input: {error}"))?;
        text
    } else {
        std::fs::read_to_string(source)
            .map_err(|error| format!("could not read {source}: {error}"))?
    };
    serde_json::from_str(&text).map_err(|error| format!("the input is not valid JSON: {error}"))
}

fn run(args: Args) -> Result<ExitCode, String> {
    // Before the runtime exists: the data folder is handed to the engines
    // through the process environment.
    let ephemeris = ephemeris::configure(args.ephe_path.as_deref())?;
    let engines = LocalEngines::new();

    // One thread on purpose: the engines note an ephemeris fallback per
    // thread, so a calculation must not move between threads.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| format!("could not start: {error}"))?;

    match args.command.as_str() {
        "engines" => {
            list_engines(&engines, &ephemeris, &args);
            Ok(ExitCode::SUCCESS)
        }
        "calc" => {
            let engine = args.engine.as_deref().unwrap_or_default();
            let body = read_body(args.input.as_deref().unwrap_or_default())?;
            if ephemeris.path.is_none() {
                eprintln!("selemene: {}", ephemeris.describe());
            }
            match runtime.block_on(engines.calculate(engine, body, args.level)) {
                Ok(response) => {
                    // Serialized from the struct, as the hosted route does,
                    // so the fields come out in the same order.
                    let text = if args.pretty {
                        serde_json::to_string_pretty(&response)
                    } else {
                        serde_json::to_string(&response)
                    };
                    println!("{}", text.map_err(|error| error.to_string())?);
                    Ok(ExitCode::SUCCESS)
                }
                Err(error) => {
                    eprintln!("{}", json!({ "error": error }));
                    Ok(ExitCode::from(1))
                }
            }
        }
        _ => {
            eprintln!("selemene: {}", ephemeris.describe());
            let server = SelemeneServer::new(Arc::new(engines), args.level, ephemeris);
            runtime.block_on(mcp::serve(server))?;
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn main() -> ExitCode {
    match parse(std::env::args().skip(1)) {
        Ok(Parsed::Help) => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        Ok(Parsed::Version) => {
            println!("selemene {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Ok(Parsed::Run(args)) => run(args).unwrap_or_else(|message| {
            eprintln!("selemene: {message}");
            ExitCode::from(1)
        }),
        Err(message) => {
            eprintln!("selemene: {message}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}
