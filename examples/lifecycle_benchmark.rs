fn main() -> Result<(), Box<dyn std::error::Error>> {
    let started = std::time::Instant::now();
    let mut args = std::env::args_os().skip(1);
    let root = args.next().ok_or("Expected library path")?;
    match args.next() {
        None => {
            hawk_scope::desktop::benchmark::run(hawk_scope::core::Library::open(root)?, started)?
        }
        Some(mode) => {
            use hawk_scope::desktop::benchmark::{CancelPhase, cancel};
            let phase = match mode.to_str() {
                Some("--cancel-decode") => CancelPhase::Decode,
                Some("--cancel-write") => CancelPhase::Write,
                _ => return Err("Expected --cancel-decode or --cancel-write".into()),
            };
            let input = args.next().ok_or("Expected WPILog input")?;
            if args.next().is_some() {
                return Err("Unexpected argument".into());
            }
            cancel(root.into(), input.into(), phase)?;
        }
    }
    Ok(())
}
