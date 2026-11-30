//! Thin browser bindings; all cryptographic work lives in the root Rust crate.
use wasm_bindgen::prelude::*;
use pequalnphash::{digest, digest_component, encode_multihash, encode_raw, Input, Mode, Variant};

fn parse_variant(value: u8) -> Result<Variant, JsValue> {
    match value { 1=>Ok(Variant::Hash1),2=>Ok(Variant::Hash2),3=>Ok(Variant::Hash3),_=>Err(JsValue::from_str("variant must be 1, 2, or 3")) }
}

/// Hash the exact message bytes. Legacy metadata parameters are accepted by
/// this browser binding during the transition, but never enter the hash input.
#[wasm_bindgen]
pub fn hash_bytes(
    variant: u8, _mode: &str, _context: &[u8], payload: &[u8],
    _salt: &[u8], _has_salt: bool, _nonce: &[u8], _has_nonce: bool, format: &str
) -> Result<Vec<u8>, JsValue> {
    let variant = parse_variant(variant)?;
    let input = Input { payload, ..Default::default() };
    let result = digest(variant, Mode::Deterministic, &input)
        .and_then(|d| match format {
            "digest" => Ok(d),
            "raw" => encode_raw(variant, &d),
            "multihash" => encode_multihash(variant, &d),
            "cidv1" => pequalnphash::encode_cidv1_raw(variant, &d),
            _ => Err(pequalnphash::Error::InvalidRawMarker),
        });
    result.map_err(|e| JsValue::from_str(&e.to_string()))
}

/// Return the original message unchanged for component-level timing.
#[wasm_bindgen]
pub fn prepare_frame_bytes(
    variant: u8, _mode: &str, _context: &[u8], payload: &[u8],
    _salt: &[u8], _has_salt: bool, _nonce: &[u8], _has_nonce: bool
) -> Result<Vec<u8>, JsValue> {
    let _ = parse_variant(variant)?;
    Ok(payload.to_vec())
}

/// Hash one component directly over the original message bytes.
#[wasm_bindgen]
pub fn hash_component_bytes(variant: u8, component: usize, message: &[u8]) -> Result<Vec<u8>, JsValue> {
    let variant = parse_variant(variant)?;
    digest_component(variant, component, message).map_err(|e| JsValue::from_str(&e.to_string()))
}

/// Encode an already-computed digest without hashing the input again.
#[wasm_bindgen]
pub fn encode_digest(variant: u8, digest_bytes: &[u8], format: &str) -> Result<Vec<u8>, JsValue> {
    let variant = parse_variant(variant)?;
    let result = match format {
        "raw" => encode_raw(variant, digest_bytes),
        "multihash" => encode_multihash(variant, digest_bytes),
        "cidv1" => pequalnphash::encode_cidv1_raw(variant, digest_bytes),
        _ => Err(pequalnphash::Error::InvalidRawMarker),
    };
    result.map_err(|e| JsValue::from_str(&e.to_string()))
}
