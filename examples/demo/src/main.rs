//! Serves the demo, or runs one of its commands, such as `migrate`.

use std::process::ExitCode;

fn main() -> ExitCode {
    app::configure().run()
}
