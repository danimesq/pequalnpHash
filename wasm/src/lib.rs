//! Thin browser bindings; all cryptographic work lives in the root Rust crate.
use wasm_bindgen::prelude::*;
use pequalnphash::{digest, encode_multihash, encode_raw, Input, Mode, Variant};

fn parse_variant(value: u8) -> Result<Variant, JsValue> {
    match value { 1=>Ok(Variant::Hash1),2=>Ok(Variant::Hash2),3=>Ok(Variant::Hash3),_=>Err(JsValue::from_str("variant must be 1, 2, or 3")) }
}
fn parse_mode(value: &str) -> Result<Mode, JsValue> {
    match value { "deterministic"=>Ok(Mode::Deterministic),"salted"=>Ok(Mode::Salted),"nonce"=>Ok(Mode::Nonce),"salt_nonce"=>Ok(Mode::SaltNonce),_=>Err(JsValue::from_str("unknown operation mode")) }
}
fn to_vec(value: Option<Vec<u8>>) -> Option<Vec<u8>> { value }

/// Hash byte arrays. Optional salt and nonce remain separate binary fields.
#[wasm_bindgen]
pub fn hash_bytes(variant: u8, mode: &str, context: &[u8], payload: &[u8], salt: Option<Vec<u8>>, nonce: Option<Vec<u8>>, format: &str) -> Result<Vec<u8>, JsValue> {
    let variant = parse_variant(variant)?;
    let mode = parse_mode(mode)?;
    let salt = to_vec(salt); let nonce = to_vec(nonce);
    let input = Input { context, payload, salt:salt.as_deref(), nonce:nonce.as_deref() };
    let digest = digest(variant,mode,&input).map_err(|e|JsValue::from_str(&e.to_string()))?;
    match format { "raw"=>encode_raw(variant,&digest), "multihash"=>encode_multihash(variant,&digest), _=>Err(pequalnphash::Error::InvalidRawMarker) }
        .map_err(|e|JsValue::from_str(&e.to_string()))
}
