//! Thin browser bindings; all cryptographic work lives in the root Rust crate.
use wasm_bindgen::prelude::*;
use pequalnphash::{digest, digest_component, encode_multihash, encode_raw, frame, frame_with_variant_id, digest_with_variant_id, Input, Mode, Variant};

fn parse_variant(value: u8) -> Result<Variant, JsValue> {
    match value { 1=>Ok(Variant::Hash1),2=>Ok(Variant::Hash2),3=>Ok(Variant::Hash3),_=>Err(JsValue::from_str("variant must be 1, 2, or 3")) }
}
fn parse_mode(value: &str) -> Result<Mode, JsValue> {
    match value { "deterministic"=>Ok(Mode::Deterministic),"salted"=>Ok(Mode::Salted),"nonce"=>Ok(Mode::Nonce),"salt_nonce"=>Ok(Mode::SaltNonce),_=>Err(JsValue::from_str("unknown operation mode")) }
}

/// Hash byte arrays. Presence flags preserve the distinction between an absent
/// field and a present-but-empty salt or nonce.
#[wasm_bindgen]
pub fn hash_bytes(
    variant: u8, mode: &str, context: &[u8], payload: &[u8],
    salt: &[u8], has_salt: bool, nonce: &[u8], has_nonce: bool, format: &str
) -> Result<Vec<u8>, JsValue> {
    let variant = parse_variant(variant)?;
    let mode = parse_mode(mode)?;
    let input = Input {
        context, payload,
        salt: if has_salt { Some(salt) } else { None },
        nonce: if has_nonce { Some(nonce) } else { None },
    };
    let result = digest(variant, mode, &input)
        .and_then(|d| match format {
            "digest" => Ok(d),
            "raw" => encode_raw(variant, &d),
            "multihash" => encode_multihash(variant, &d),
            "cidv1" => pequalnphash::encode_cidv1_raw(variant, &d),
            _ => Err(pequalnphash::Error::InvalidRawMarker),
        });
    result.map_err(|e| JsValue::from_str(&e.to_string()))
}


/// Hash byte arrays with an explicit legacy-frame switch.
#[wasm_bindgen]
pub fn hash_bytes_with_variant_id(
    variant: u8, mode: &str, context: &[u8], payload: &[u8],
    salt: &[u8], has_salt: bool, nonce: &[u8], has_nonce: bool, format: &str,
    include_variant_id: bool
) -> Result<Vec<u8>, JsValue> {
    let variant = parse_variant(variant)?;
    let mode = parse_mode(mode)?;
    let input = Input { context, payload, salt: if has_salt { Some(salt) } else { None }, nonce: if has_nonce { Some(nonce) } else { None } };
    let result = digest_with_variant_id(variant, mode, &input, include_variant_id)
        .and_then(|d| match format {
            "digest" => Ok(d),
            "raw" => encode_raw(variant, &d),
            "multihash" => encode_multihash(variant, &d),
            "cidv1" => pequalnphash::encode_cidv1_raw(variant, &d),
            _ => Err(pequalnphash::Error::InvalidRawMarker),
        });
    result.map_err(|e| JsValue::from_str(&e.to_string()))
}

/// Build the canonical frame separately so the browser can time each component.
#[wasm_bindgen]
pub fn prepare_frame_bytes(variant: u8, mode: &str, context: &[u8], payload: &[u8], salt: &[u8], has_salt: bool, nonce: &[u8], has_nonce: bool) -> Result<Vec<u8>, JsValue> {
    let variant = parse_variant(variant)?;
    let mode = parse_mode(mode)?;
    let input = Input { context, payload, salt: if has_salt { Some(salt) } else { None }, nonce: if has_nonce { Some(nonce) } else { None } };
    frame(variant, mode, &input).map_err(|e| JsValue::from_str(&e.to_string()))
}

/// Build the canonical frame with an explicit legacy-frame switch.
#[wasm_bindgen]
pub fn prepare_frame_bytes_with_variant_id(variant: u8, mode: &str, context: &[u8], payload: &[u8], salt: &[u8], has_salt: bool, nonce: &[u8], has_nonce: bool, include_variant_id: bool) -> Result<Vec<u8>, JsValue> {
    let variant = parse_variant(variant)?;
    let mode = parse_mode(mode)?;
    let input = Input { context, payload, salt: if has_salt { Some(salt) } else { None }, nonce: if has_nonce { Some(nonce) } else { None } };
    frame_with_variant_id(variant, mode, &input, include_variant_id).map_err(|e| JsValue::from_str(&e.to_string()))
}

/// Hash one component over the canonical frame. Component index is zero-based.
#[wasm_bindgen]
pub fn hash_component_bytes(variant: u8, component: usize, framed: &[u8]) -> Result<Vec<u8>, JsValue> {
    let variant = parse_variant(variant)?;
    digest_component(variant, component, framed).map_err(|e| JsValue::from_str(&e.to_string()))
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
