//! Recompiles the crate when the embedded admin bundle changes.

fn main() {
    println!("cargo::rerun-if-changed=dist");
}
