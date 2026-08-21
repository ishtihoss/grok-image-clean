use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Parser;
use grok_image_clean::{clean_image, extension_for_mime, format_bytes};
use serde::Serialize;

/// Re-encode images the way Grok Build normalizes chat attachments.
///
/// Default: always re-encode so EXIF / XMP / IPTC / C2PA are dropped.
/// `--match-grok` keeps Grok's passthrough for files already under cap.
#[derive(Parser, Debug)]
#[command(name = "grok-image-clean", version)]
struct Args {
    /// Input image path.
    input: PathBuf,
    /// Output path. Default: `<stem>.clean.<jpg|png>` next to the input.
    #[arg(short, long)]
    output: Option<PathBuf>,
    /// Only re-encode when over Grok Build's 1.5 MB / 2000 px / 2.4 Mpx caps.
    #[arg(long)]
    match_grok: bool,
    /// Print a machine-readable result object (for a later MCP wrapper).
    #[arg(long)]
    json: bool,
    /// Write image bytes to stdout instead of a file. JSON (if any) goes to stderr.
    #[arg(long)]
    stdout: bool,
}

#[derive(Serialize)]
struct JsonResult<'a> {
    ok: bool,
    input: &'a Path,
    output: Option<&'a Path>,
    mime: &'a str,
    original_bytes: usize,
    output_bytes: usize,
    original_width: u32,
    original_height: u32,
    output_width: u32,
    output_height: u32,
    passthrough: bool,
    metadata_stripped: bool,
}

fn main() -> ExitCode {
    let args = Args::parse();
    match run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: Args) -> Result<(), String> {
    let raw = fs::read(&args.input).map_err(|e| format!("read {}: {e}", args.input.display()))?;
    let always = !args.match_grok;
    let result = clean_image(&raw, always).map_err(|e| e.to_string())?;

    let default_out = args.input.with_file_name(format!(
        "{}.clean.{}",
        args.input
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("image"),
        extension_for_mime(result.mime)
    ));
    let out_path = args.output.as_ref().unwrap_or(&default_out);

    if args.stdout {
        io::stdout()
            .write_all(&result.bytes)
            .map_err(|e| format!("stdout: {e}"))?;
    } else {
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("mkdir: {e}"))?;
        }
        fs::write(out_path, &result.bytes).map_err(|e| format!("write {}: {e}", out_path.display()))?;
    }

    let payload = JsonResult {
        ok: true,
        input: &args.input,
        output: if args.stdout { None } else { Some(out_path.as_path()) },
        mime: result.mime,
        original_bytes: result.original_bytes,
        output_bytes: result.bytes.len(),
        original_width: result.original_width,
        original_height: result.original_height,
        output_width: result.output_width,
        output_height: result.output_height,
        passthrough: result.passthrough,
        metadata_stripped: !result.passthrough,
    };

    if args.json {
        let line = serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?;
        if args.stdout {
            eprintln!("{line}");
        } else {
            println!("{line}");
        }
    } else if !args.stdout {
        let verb = if result.passthrough { "copied" } else { "cleaned" };
        println!(
            "{verb}  {}: {} ({}x{}) → {} ({}x{})  {}",
            args.input.display(),
            format_bytes(result.original_bytes as u64),
            result.original_width,
            result.original_height,
            format_bytes(result.bytes.len() as u64),
            result.output_width,
            result.output_height,
            out_path.display()
        );
    }
    Ok(())
}
