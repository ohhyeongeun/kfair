use std::process::ExitCode;

fn main() -> ExitCode {
    match kfair_rs::cli::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::FAILURE
        }
    }
}
