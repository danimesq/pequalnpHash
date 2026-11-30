//! CLI for pequalnpHash. Optional salt is supplied as hex; nonce/context are UTF-8.
use pequalnphash::{digest, encode_multihash, encode_raw, Input, Mode, Variant};
use std::{env, process};

fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }
fn parse_hex(s: &str) -> Result<Vec<u8>, String> {
    if s.len() % 2 != 0 { return Err("salt hex must have an even number of characters".into()); }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i+2],16).map_err(|_|"salt must be hexadecimal".into())).collect()
}
fn usage() -> ! {
    eprintln!("usage: pequalnp <1|2|3> <message> [raw|multihash] [deterministic|salted|nonce|salt_nonce] [salt-hex|-] [nonce-utf8|-] [context-utf8]");
    process::exit(2)
}
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 { usage(); }
    let variant = match args[1].as_str() {
        "1" => Variant::Hash1, "2" => Variant::Hash2, "3" => Variant::Hash3, _ => usage(),
    };
    let format = args.get(3).map(String::as_str).unwrap_or("raw");
    if format != "raw" && format != "multihash" { usage(); }
    let mode = match args.get(4).map(String::as_str).unwrap_or("deterministic") {
        "deterministic" => Mode::Deterministic, "salted" => Mode::Salted,
        "nonce" => Mode::Nonce, "salt_nonce" => Mode::SaltNonce, _ => usage(),
    };
    let salt = match args.get(5).map(String::as_str).unwrap_or("-") {
        "-" => None, value => Some(parse_hex(value).unwrap_or_else(|e| { eprintln!("{e}"); process::exit(2) })),
    };
    let nonce = match args.get(6).map(String::as_str).unwrap_or("-") {
        "-" => None, value => Some(value.as_bytes().to_vec()),
    };
    let context = args.get(7).map(String::as_bytes).unwrap_or(b"pequalnpHash/content");
    let input = Input {
        context, payload:args[2].as_bytes(),
        salt:salt.as_deref(), nonce:nonce.as_deref(),
    };
    let result = digest(variant,mode,&input).and_then(|d| {
        match format { "raw" => encode_raw(variant,&d), "multihash" => encode_multihash(variant,&d), _ => unreachable!() }
    });
    match result {
        Ok(bytes) => println!("{}",hex(&bytes)),
        Err(e) => { eprintln!("hash failed: {e}"); process::exit(1); }
    }
}
