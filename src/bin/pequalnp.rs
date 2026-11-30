//! Minimal CLI for hashing a UTF-8 argument.
use pequalnphash::{digest, encode_multihash, encode_raw, Input, Mode, Variant};
use std::{env, process};

fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: pequalnp <1|2|3> <message> [raw|multihash]");
        process::exit(2);
    }
    let variant = match args[1].as_str() {
        "1" => Variant::Hash1, "2" => Variant::Hash2, "3" => Variant::Hash3,
        _ => { eprintln!("variant must be 1, 2, or 3"); process::exit(2); }
    };
    let input = Input { context:b"pequalnpHash/content", payload:args[2].as_bytes(), ..Default::default() };
    let result = digest(variant, Mode::Deterministic, &input).and_then(|d| {
        match args.get(3).map(String::as_str).unwrap_or("raw") {
            "raw" => encode_raw(variant,&d),
            "multihash" => encode_multihash(variant,&d),
            _ => { eprintln!("format must be raw or multihash"); process::exit(2); }
        }
    });
    match result { Ok(bytes) => println!("{}",hex(&bytes)), Err(e) => { eprintln!("hash failed: {e}"); process::exit(1); } }
}
