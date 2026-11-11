mod telemetry_plot;
mod ui;
use hawk_scope::data::{self, Cancellation};
use std::io::Write;
fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.is_empty() || args == ["desktop"] {
        ui::run();
        return;
    }
    if args == ["--help"] || args == ["help"] {
        println!(
            "Hawk Scope synthetic GPUI prototype\n  hawk-scope [desktop]\n  hawk-scope catalog\n  hawk-scope query <SQL>\nSQL is read-only, capped at 500 rows / 1 MiB; Ctrl-C cancels. Output is JSON."
        );
        return;
    }
    let sql = match args.as_slice() {
        [command] if command == "catalog" => data::CATALOG_SQL,
        [command, sql] if command == "query" => sql,
        _ => {
            eprintln!(
                "{}",
                serde_json::json!({"kind":"arguments","message":"Use --help; query requires one quoted SQL argument"})
            );
            std::process::exit(2);
        }
    };
    let token = Cancellation::default();
    let handler = token.clone();
    if let Err(e) = ctrlc::set_handler(move || handler.cancel()) {
        eprintln!(
            "{}",
            serde_json::json!({"kind":"signal","message":e.to_string()})
        );
        std::process::exit(1);
    }
    match data::query(sql, token) {
        Ok(result) => {
            let mut out = std::io::stdout().lock();
            if serde_json::to_writer(&mut out, &result).is_err() || writeln!(out).is_err() {
                std::process::exit(1);
            }
        }
        Err(error) => {
            eprintln!("{}", serde_json::to_string(&error).unwrap());
            std::process::exit(if error.kind == "cancelled" { 130 } else { 1 });
        }
    }
}
