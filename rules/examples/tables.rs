//! Prints the number tables of docs/DESIGN.md: cargo run --release -p nights-rules --example tables
#[path = "../tests/common/tables.rs"]
mod tables;

fn main() {
    tables::tables().iter().for_each(|t| println!("{t}"));
}
