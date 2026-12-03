mod helpers;
pub mod stream;

#[derive(Debug)]
enum RequestRange {
    Range(u64, u64, u64),
    Invalid,
}
