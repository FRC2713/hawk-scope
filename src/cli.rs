use clap::{Parser, Subcommand};
use hawk_scope::core::{Control, Error, Library, Result, query::Limits};
use serde_json::{Value, json};
use std::{
    io::{Read, Write},
    path::PathBuf,
    time::Duration,
};
#[derive(Parser)]
#[command(version, about = "Offline robot telemetry catalog")]
struct Args {
    #[arg(long, default_value = "hawk-library", global = true)]
    library: PathBuf,
    #[arg(long, global = true)]
    json: bool,
    #[arg(long, global = true)]
    timeout_seconds: Option<u64>,
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    Runtime,
    Robot {
        #[command(subcommand)]
        command: RobotCommand,
    },
    Catalog {
        #[arg(value_parser=["robots","sessions","recordings","sources","fields"])]
        kind: String,
        #[arg(long)]
        robot: Option<String>,
    },
    Schema {
        #[arg(long)]
        robot: String,
    },
    Import {
        #[arg(long)]
        robot: String,
        path: PathBuf,
    },
    Query {
        #[arg(long, conflicts_with = "file")]
        sql: Option<String>,
        #[arg(long)]
        file: Option<PathBuf>,
        #[arg(long, default_value_t = 10000)]
        max_rows: usize,
        #[arg(long, default_value_t = 16777216)]
        max_bytes: usize,
    },
    #[cfg(feature = "desktop")]
    Desktop,
}
#[derive(Subcommand)]
enum RobotCommand {
    Create {
        #[arg(long)]
        name: String,
        #[arg(long)]
        season: i32,
        #[arg(long)]
        team: Option<i32>,
    },
}
fn value<T: serde::Serialize>(v: T) -> Result<Value> {
    serde_json::to_value(v).map_err(|e| Error::new("serialization", e))
}
pub fn run() -> i32 {
    let args = match Args::try_parse() {
        Ok(a) => a,
        Err(e) => {
            if matches!(
                e.kind(),
                clap::error::ErrorKind::DisplayHelp | clap::error::ErrorKind::DisplayVersion
            ) {
                let _ = e.print();
                return 0;
            }
            let envelope = json!({"api_version":1,"ok":false,"error":{"code":"invalid_arguments","message":e.to_string()}});
            println!("{envelope}");
            return 2;
        }
    };
    let timeout =
        args.timeout_seconds
            .unwrap_or(if matches!(&args.command, Command::Import { .. }) {
                1800
            } else {
                120
            });
    let control = Control::new(Duration::from_secs(timeout));
    let cancel = control.clone();
    let _ = ctrlc::set_handler(move || cancel.cancel());
    let result = (|| -> Result<Value> {
        let library = Library::open(args.library)?;
        match args.command {
            Command::Runtime => library.runtime_info(&control),
            Command::Robot {
                command: RobotCommand::Create { name, season, team },
            } => Ok(json!({"robot_id":library.create_robot(&name,season,team,&control)?})),
            Command::Catalog { kind, robot } => {
                value(library.discover(&kind, robot.as_deref(), &control)?)
            }
            Command::Schema { robot } => {
                let r = library.discover("robots", Some(&robot), &control)?;
                if r.rows.is_empty() {
                    return Err(Error::new("missing_entity", "Robot does not exist"));
                }
                Ok(
                    json!({"relation":format!("memory.raw.robot_{robot}"),"fields":library.discover("fields",Some(&robot),&control)?}),
                )
            }
            Command::Import { robot, path } => value(library.import(&path, &robot, &control)?),
            Command::Query {
                sql,
                file,
                max_rows,
                max_bytes,
            } => {
                let sql = if let Some(s) = sql {
                    s
                } else if let Some(p) = file {
                    std::fs::read_to_string(p)?
                } else {
                    let mut s = String::new();
                    std::io::stdin().read_to_string(&mut s)?;
                    s
                };
                value(library.query(
                    &sql,
                    Limits {
                        rows: max_rows,
                        bytes: max_bytes,
                    },
                    &control,
                )?)
            }
            #[cfg(feature = "desktop")]
            Command::Desktop => {
                hawk_scope::desktop::run(library)?;
                Ok(json!({"status":"closed"}))
            }
        }
    })();
    let (envelope, code) = match result {
        Ok(data) => (json!({"api_version":1,"ok":true,"data":data}), 0),
        Err(error) => {
            let code = if error.code == "cancelled" { 130 } else { 1 };
            (json!({"api_version":1,"ok":false,"error":error}), code)
        }
    };
    let mut stdout = std::io::stdout().lock();
    if writeln!(stdout, "{envelope}").is_err() {
        return 1;
    }
    code
}
