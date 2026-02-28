# eventsum

## Building

1. Clone the repository
2. Install a stable release of Rust
3. `$ cargo build --release`
4. The produced binary will be in `./target/release/eventsum`

## Testing

Same setup as building, only use `cargo run -- --input file.jsonl --pretty`
with whatever flags you want. Your `./file.jsonl` contains the example input.

## Notes

- Parsing is implemented using a buffered reader, though at no point are the
entire contents of the input file loaded into memory. This means that the
program can go without OOMing as long as it's possible to allocate all the
`ts`, `user` and `action` values into memory, as well as their respective
`LogLine` structs. While those do have to be stored in memory, implementing an
iterator-based approach would take more time and require more code than is
needed for this assignment.
- The entire project has 40 dependencies, including transitive ones. The direct
dependencies are `clap`, `eyre`, `serde` and `serde_json`, which are all useful
crates that reduce the size of this program's codebase greatly, while being
neither unrecognized nor bloated.
