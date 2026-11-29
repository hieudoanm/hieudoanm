use harness::omni::cli;

fn main() {
    let matches = match cli::command().try_get_matches() {
        Ok(m) => m,
        Err(e) => e.exit(),
    };
    let result = cli::dispatch(&matches);
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("Error: {e:#}");
            std::process::exit(1);
        }
    }
}
