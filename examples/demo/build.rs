//! Recompiles the demo when a migration is added, changed or renamed.

fn main() {
    println!("cargo::rerun-if-changed=database/migrations");
}
