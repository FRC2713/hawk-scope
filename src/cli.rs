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
        #[arg(value_parser=["robots","sessions","recordings","sources","fields","source_provenance"])]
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
        #[arg(long)]
        allow_additional_robot: bool,
        /// Explicit native run directory (all descendant .hoot files).
        #[arg(long, conflicts_with = "paths")]
        run_directory: Option<PathBuf>,
        #[arg(long, conflicts_with = "session")]
        new_session: Option<String>,
        #[arg(long)]
        session: Option<String>,
        #[arg(required_unless_present = "run_directory", num_args = 1..)]
        paths: Vec<PathBuf>,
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
fn read_sql(file: Option<PathBuf>, control: &Control) -> Result<String> {
    let (sender, receiver) = std::sync::mpsc::channel();
    // File/pipe reads can block in the OS. The command waits cancellably; the
    // process exit closes the one input worker if its producer never sends EOF.
    std::thread::spawn(move || {
        let result = (|| -> Result<String> {
            let input: Box<dyn Read> = match file {
                Some(path) => Box::new(std::fs::File::open(path)?),
                None => Box::new(std::io::stdin()),
            };
            let mut bytes = Vec::new();
            input
                .take((hawk_scope::core::query::MAX_SQL_BYTES + 1) as u64)
                .read_to_end(&mut bytes)?;
            if bytes.len() > hawk_scope::core::query::MAX_SQL_BYTES {
                return Err(Error::new(
                    "invalid_sql",
                    "SQL exceeds the 1 MiB input limit",
                ));
            }
            String::from_utf8(bytes).map_err(|e| Error::new("invalid_sql", e))
        })();
        let _ = sender.send(result);
    });
    loop {
        control.check()?;
        match receiver.recv_timeout(Duration::from_millis(10)) {
            Ok(result) => return control.check().and(result),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                return Err(Error::new("io", "SQL input worker stopped unexpectedly"));
            }
        }
    }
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
    let result = (|| -> Result<Value> {
        let control = Control::try_new(Duration::from_secs(timeout))?;
        let cancel = control.clone();
        let _ = ctrlc::set_handler(move || cancel.cancel());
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
            Command::Import {
                robot,
                paths,
                allow_additional_robot,
                run_directory,
                new_session,
                session,
            } => {
                let options = hawk_scope::core::import::ImportOptions {
                    allow_additional_robot,
                };
                let paths = if let Some(directory) = &run_directory {
                    hawk_scope::core::import::run_files(directory)?
                } else {
                    paths
                };
                let destination = new_session
                    .map(
                        |label| hawk_scope::core::import::ImportDestination::CreateSession {
                            label,
                        },
                    )
                    .or_else(|| {
                        session.map(|session_id| {
                            hawk_scope::core::import::ImportDestination::AttachSession {
                                session_id,
                            }
                        })
                    });
                if run_directory.is_some() && destination.is_none() {
                    return Err(Error::new(
                        "destination_required",
                        "Choose --new-session NAME or --session ID for this run",
                    ));
                }
                if paths.len() == 1 && destination.is_none() {
                    value(library.import_with_options(&paths[0], &robot, options, &control)?)
                } else {
                    let batch = if let Some(destination) = destination {
                        library.import_selection_with_progress(
                            &paths,
                            &robot,
                            options,
                            &hawk_scope::core::import::ImportSelection {
                                destination,
                                run_directory,
                            },
                            &control,
                            |_, _| Ok(()),
                        )?
                    } else {
                        library.import_batch(&paths, &robot, options, &control)
                    };
                    if batch.complete {
                        value(batch)
                    } else {
                        let cancelled =
                            batch.files.iter().any(|file| match &file.outcome {
                                hawk_scope::core::import::ImportFileOutcome::Failed { error }
                                | hawk_scope::core::import::ImportFileOutcome::NotAttempted {
                                    error,
                                } => error.code == "cancelled",
                                _ => false,
                            });
                        let mut error = Error::new(
                            if cancelled {
                                "cancelled"
                            } else {
                                "batch_incomplete"
                            },
                            "Some files were not imported; inspect per-file results before retrying",
                        );
                        error.details = Some(value(batch)?);
                        Err(error)
                    }
                }
            }
            Command::Query {
                sql,
                file,
                max_rows,
                max_bytes,
            } => {
                let sql = if let Some(s) = sql {
                    s
                } else {
                    read_sql(file, &control)?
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
            let code = match error.code.as_str() {
                "cancelled" => 130,
                "invalid_arguments" => 2,
                _ => 1,
            };
            (json!({"api_version":1,"ok":false,"error":error}), code)
        }
    };
    let mut stdout = std::io::stdout().lock();
    if writeln!(stdout, "{envelope}").is_err() {
        return 1;
    }
    code
}
