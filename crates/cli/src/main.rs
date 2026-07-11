use clap::Parser;
use parser::parser::parse_file;
use render::TagInfo;
use std::io::Write;
use std::path::Path;

#[derive(Parser)]
#[command(
    name = "rungviz",
    about = "Parse .rungs files and generate ladder diagram HTML"
)]
struct Cli {
    /// Path to .rungs file(s)
    files: Vec<String>,

    /// Output directory (default: stdout)
    #[arg(short = 'o', long)]
    output_dir: Option<String>,
}

#[derive(Debug)]
enum CliError {
    Parse(String),
    Io(String),
}

impl std::fmt::Display for CliError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CliError::Parse(e) => write!(f, "parse error: {e}"),
            CliError::Io(e) => write!(f, "io error: {e}"),
        }
    }
}

impl std::error::Error for CliError {}

fn main() {
    let cli = Cli::parse();
    if cli.files.is_empty() {
        eprintln!("Usage: rungviz <file> [-o <dir>]");
        std::process::exit(1);
    }
    for path in &cli.files {
        let result = process_file(path, cli.output_dir.as_deref());
        if let Err(e) = result {
            eprintln!("rungviz: {path}: {e}");
            std::process::exit(1);
        }
    }
}

fn process_file(path: &str, output_dir: Option<&str>) -> Result<(), CliError> {
    let rungs = parse_file(path).map_err(|e| CliError::Parse(e.to_string()))?;
    let aoi = &rungs.aoi;

    let first_routine = aoi
        .routines
        .values()
        .next()
        .ok_or_else(|| CliError::Parse("no routines found".into()))?;

    let networks = parser::parser::parse_ladder(&first_routine.content)
        .map_err(|e| CliError::Parse(e.to_string()))?;

    let grid = ascii::ascii_layout(&networks, Some(&build_defaults(&aoi.tags)));

    let inputs = convert_tags(&aoi.tags.input);
    let outputs = convert_tags(&aoi.tags.output);
    let locals = convert_tags(&aoi.tags.local);

    let html = render::render_html(
        &grid,
        &aoi.name,
        &aoi.description,
        &inputs,
        &outputs,
        &locals,
    );

    match output_dir {
        Some(dir) => {
            let input = Path::new(path);
            let stem = input
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("output");
            let out_path = Path::new(dir).join(format!("{stem}.html"));
            let mut file =
                std::fs::File::create(&out_path).map_err(|e| CliError::Io(e.to_string()))?;
            file.write_all(html.as_bytes())
                .map_err(|e| CliError::Io(e.to_string()))?;
            eprintln!("wrote {}", out_path.display());
        }
        None => {
            print!("{html}");
        }
    }

    Ok(())
}

fn convert_tags(tags: &[parser::ast::Tag]) -> Vec<TagInfo> {
    tags.iter()
        .map(|t| TagInfo {
            name: t.name.clone(),
            data_type: format!("{:?}", t.data_type),
            default_value: t.default_value.as_ref().map(|v| format!("{v:?}")),
        })
        .collect()
}

fn build_defaults(tags: &parser::ast::Tags) -> ascii::TagDefaults {
    let mut defaults = ascii::TagDefaults::new();
    let all = tags
        .input
        .iter()
        .chain(tags.output.iter())
        .chain(tags.local.iter());
    for t in all {
        let mut params = std::collections::HashMap::new();
        if let Some(ref dv) = t.default_value {
            match dv {
                serde_yaml::Value::Mapping(m) => {
                    for (k, v) in m {
                        let key = match k {
                            serde_yaml::Value::String(s) => s.clone(),
                            other => format!("{other:?}"),
                        };
                        let val = match v {
                            serde_yaml::Value::Number(n) => n.as_f64().map_or_else(
                                || format!("{n}"),
                                |f| {
                                    if f.fract() == 0.0 {
                                        format!("{f:.0}")
                                    } else {
                                        format!("{f}")
                                    }
                                },
                            ),
                            serde_yaml::Value::String(s) => s.clone(),
                            serde_yaml::Value::Bool(b) => b.to_string(),
                            other => format!("{other:?}"),
                        };
                        params.insert(key, val);
                    }
                }
                _ => {}
            }
        }
        defaults.insert(t.name.clone(), params);
    }
    defaults
}
