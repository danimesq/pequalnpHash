//! pequalnpHash reference implementation.
//!
//! All component algorithms receive the exact same canonical frame and run
//! independently. This crate is experimental and has not received an
//! independent cryptographic audit.

use blake3;
use sha3::{Digest as Sha3Digest, Sha3_512};
use skein::{Digest as SkeinDigest, Skein1024_1024, Skein256_256, Skein512_512};

const DOMAIN: &[u8] = b"pequalnpHash";
pub const FRAME_VERSION: u8 = 2;
pub const LEGACY_FRAME_VERSION: u8 = 1;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Variant { Hash1 = 1, Hash2 = 2, Hash3 = 3 }

impl Variant {
    pub fn digest_len(self) -> usize {
        match self { Self::Hash1 => 64, Self::Hash2 => 160, Self::Hash3 => 224 }
    }
    pub fn marker(self) -> &'static [u8; 4] {
        match self { Self::Hash1 => b"24x1", Self::Hash2 => b"24x2", Self::Hash3 => b"24x3" }
    }
    pub fn multicodec(self) -> u64 {
        match self { Self::Hash1 => 0x310241, Self::Hash2 => 0x310242, Self::Hash3 => 0x310243 }
    }
    pub fn from_multicodec(code: u64) -> Result<Self, Error> {
        match code { 0x310241 => Ok(Self::Hash1), 0x310242 => Ok(Self::Hash2), 0x310243 => Ok(Self::Hash3), _ => Err(Error::UnknownMulticodec) }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Mode { Deterministic = 0, Salted = 1, Nonce = 2, SaltNonce = 3 }

#[derive(Clone, Debug, Default)]
pub struct Input<'a> {
    pub context: &'a [u8],
    pub salt: Option<&'a [u8]>,
    pub nonce: Option<&'a [u8]>,
    pub payload: &'a [u8],
}

impl Mode {
    pub fn from_fields(salt: Option<&[u8]>, nonce: Option<&[u8]>) -> Result<Self, Error> {
        match (salt.is_some(), nonce.is_some()) {
            (false, false) => Ok(Self::Deterministic),
            (true, false) => Ok(Self::Salted),
            (false, true) => Ok(Self::Nonce),
            (true, true) => Ok(Self::SaltNonce),
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum Error {
    FieldTooLong,
    ModeMismatch,
    UnknownMulticodec,
    InvalidVarint,
    NonCanonicalVarint,
    Truncated,
    InvalidDigestLength,
    InvalidRawMarker,
}
impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { write!(f, "{:?}", self) }
}
impl std::error::Error for Error {}

fn push_u32(out: &mut Vec<u8>, n: usize) -> Result<(), Error> {
    let n = u32::try_from(n).map_err(|_| Error::FieldTooLong)?;
    out.extend_from_slice(&n.to_be_bytes()); Ok(())
}
fn push_u64(out: &mut Vec<u8>, n: usize) -> Result<(), Error> {
    let n = u64::try_from(n).map_err(|_| Error::FieldTooLong)?;
    out.extend_from_slice(&n.to_be_bytes()); Ok(())
}

/// Build the default canonical frame v2, which omits the composition identifier.
/// Salt and nonce presence must match the mode.
pub fn frame(variant: Variant, mode: Mode, input: &Input<'_>) -> Result<Vec<u8>, Error> {
    frame_with_variant_id(variant, mode, input, false)
}

/// Build a canonical frame, optionally including the composition identifier.
/// `include_variant_id = true` selects legacy frame v1; false selects frame v2.
pub fn frame_with_variant_id(variant: Variant, mode: Mode, input: &Input<'_>, include_variant_id: bool) -> Result<Vec<u8>, Error> {
    if Mode::from_fields(input.salt, input.nonce)? != mode { return Err(Error::ModeMismatch); }
    let mut out = Vec::with_capacity(DOMAIN.len() + input.context.len() + input.payload.len() + 32);
    out.extend_from_slice(DOMAIN);
    out.push(if include_variant_id { LEGACY_FRAME_VERSION } else { FRAME_VERSION });
    if include_variant_id { out.push(variant as u8); }
    out.push(mode as u8);
    push_u32(&mut out, input.context.len())?;
    out.extend_from_slice(input.context);
    let salt = input.salt.unwrap_or(&[]);
    push_u32(&mut out, salt.len())?;
    out.extend_from_slice(salt);
    let nonce = input.nonce.unwrap_or(&[]);
    push_u32(&mut out, nonce.len())?;
    out.extend_from_slice(nonce);
    push_u64(&mut out, input.payload.len())?;
    out.extend_from_slice(input.payload);
    Ok(out)
}

/// Compute one independent component over the shared canonical frame.
pub fn digest_component(variant: Variant, component: usize, framed: &[u8]) -> Result<Vec<u8>, Error> {
    let result = match (variant, component) {
        (_, 0) => blake3::hash(framed).as_bytes().to_vec(),
        (Variant::Hash1, 1) => { let mut h = Skein256_256::new(); h.update(framed); h.finalize().to_vec() },
        (Variant::Hash2, 1) => { let mut h = Skein512_512::new(); h.update(framed); h.finalize().to_vec() },
        (Variant::Hash2, 2) => { let mut h = Sha3_512::new(); h.update(framed); h.finalize().to_vec() },
        (Variant::Hash3, 1) => { let mut h = Sha3_512::new(); h.update(framed); h.finalize().to_vec() },
        (Variant::Hash3, 2) => { let mut h = Skein1024_1024::new(); h.update(framed); h.finalize().to_vec() },
        _ => return Err(Error::InvalidDigestLength),
    };
    Ok(result)
}

/// Compute the full parallel composition. No component is fed another digest.
pub fn digest(variant: Variant, mode: Mode, input: &Input<'_>) -> Result<Vec<u8>, Error> {
    digest_with_variant_id(variant, mode, input, false)
}

/// Compute a composition using frame v2 by default, or legacy frame v1 when requested.
pub fn digest_with_variant_id(variant: Variant, mode: Mode, input: &Input<'_>, include_variant_id: bool) -> Result<Vec<u8>, Error> {
    let framed = frame_with_variant_id(variant, mode, input, include_variant_id)?;
    let mut out = Vec::with_capacity(variant.digest_len());
    out.extend_from_slice(blake3::hash(&framed).as_bytes());
    match variant {
        Variant::Hash1 => {
            let mut h = Skein256_256::new(); h.update(&framed); out.extend_from_slice(&h.finalize());
        }
        Variant::Hash2 => {
            let mut h = Skein512_512::new(); h.update(&framed); out.extend_from_slice(&h.finalize());
            let mut h = Sha3_512::new(); h.update(&framed); out.extend_from_slice(&h.finalize());
        }
        Variant::Hash3 => {
            let mut h = Sha3_512::new(); h.update(&framed); out.extend_from_slice(&h.finalize());
            let mut h = Skein1024_1024::new(); h.update(&framed); out.extend_from_slice(&h.finalize());
        }
    }
    debug_assert_eq!(out.len(), variant.digest_len());
    Ok(out)
}

pub fn encode_raw(variant: Variant, digest: &[u8]) -> Result<Vec<u8>, Error> {
    if digest.len() != variant.digest_len() { return Err(Error::InvalidDigestLength); }
    let mut out = Vec::with_capacity(4 + digest.len());
    out.extend_from_slice(variant.marker()); out.extend_from_slice(digest); Ok(out)
}

pub fn encode_varint(mut value: u64, out: &mut Vec<u8>) {
    while value >= 0x80 { out.push((value as u8) | 0x80); value >>= 7; }
    out.push(value as u8);
}

pub fn decode_varint(input: &[u8], offset: &mut usize) -> Result<u64, Error> {
    let start = *offset;
    let mut value = 0u64;
    let mut shift = 0u32;
    loop {
        let byte = *input.get(*offset).ok_or(Error::Truncated)?;
        *offset += 1;
        if shift >= 64 || (shift == 63 && byte > 1) { return Err(Error::InvalidVarint); }
        value |= ((byte & 0x7f) as u64) << shift;
        if byte & 0x80 == 0 { break; }
        shift += 7;
        if *offset - start >= 10 { return Err(Error::InvalidVarint); }
    }
    let mut canonical = Vec::new(); encode_varint(value, &mut canonical);
    if canonical.as_slice() != &input[start..*offset] { return Err(Error::NonCanonicalVarint); }
    Ok(value)
}

pub fn encode_multihash(variant: Variant, digest: &[u8]) -> Result<Vec<u8>, Error> {
    if digest.len() != variant.digest_len() { return Err(Error::InvalidDigestLength); }
    let mut out = Vec::with_capacity(12 + digest.len());
    encode_varint(variant.multicodec(), &mut out);
    encode_varint(digest.len() as u64, &mut out);
    out.extend_from_slice(digest);
    Ok(out)
}

/// Encode a CIDv1 using the raw (0x55) content codec and this project's
/// experimental Multihash code. The returned bytes are binary CID bytes;
/// callers may render them with a Multibase such as base32-lowercase ('b').
pub fn encode_cidv1_raw(variant: Variant, digest: &[u8]) -> Result<Vec<u8>, Error> {
    const CIDV1: u64 = 1;
    const RAW_CODEC: u64 = 0x55;
    let multihash = encode_multihash(variant, digest)?;
    let mut out = Vec::with_capacity(2 + multihash.len());
    encode_varint(CIDV1, &mut out);
    encode_varint(RAW_CODEC, &mut out);
    out.extend_from_slice(&multihash);
    Ok(out)
}

pub fn decode_multihash(input: &[u8]) -> Result<(Variant, &[u8]), Error> {
    let mut offset = 0;
    let variant = Variant::from_multicodec(decode_varint(input, &mut offset)?)?;
    let length = decode_varint(input, &mut offset)? as usize;
    if length != variant.digest_len() { return Err(Error::InvalidDigestLength); }
    let end = offset.checked_add(length).ok_or(Error::Truncated)?;
    if end != input.len() { return Err(Error::Truncated); }
    Ok((variant, &input[offset..end]))
}

pub fn decode_raw(input: &[u8]) -> Result<(Variant, &[u8]), Error> {
    if input.len() < 4 { return Err(Error::Truncated); }
    let variant = match &input[..4] {
        b"24x1" => Variant::Hash1, b"24x2" => Variant::Hash2,
        b"24x3" => Variant::Hash3, _ => return Err(Error::InvalidRawMarker),
    };
    if input.len() != 4 + variant.digest_len() { return Err(Error::InvalidDigestLength); }
    Ok((variant, &input[4..]))
}

/// Compare complete digests without an early exit on the first differing byte.
pub fn verify_digest(variant: Variant, mode: Mode, input: &Input<'_>, expected: &[u8]) -> Result<bool, Error> {
    if expected.len() != variant.digest_len() { return Err(Error::InvalidDigestLength); }
    let actual = digest(variant, mode, input)?;
    let difference = actual.iter().zip(expected).fold(0u8, |acc, (a, b)| acc | (a ^ b));
    Ok(difference == 0)
}

/// Parse a raw envelope, enforce the selected variant, and verify its full digest.
pub fn verify_raw(mode: Mode, input: &Input<'_>, encoded: &[u8]) -> Result<bool, Error> {
    let (variant, expected) = decode_raw(encoded)?;
    verify_digest(variant, mode, input, expected)
}

/// Parse a Multihash envelope, enforce its code and length, and verify its digest.
pub fn verify_multihash(mode: Mode, input: &Input<'_>, encoded: &[u8]) -> Result<bool, Error> {
    let (variant, expected) = decode_multihash(encoded)?;
    verify_digest(variant, mode, input, expected)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn variants_have_normative_lengths() {
        for (v, n) in [(Variant::Hash1,64),(Variant::Hash2,160),(Variant::Hash3,224)] {
            let input = Input { context:b"test", payload:b"abc", ..Default::default() };
            assert_eq!(digest(v, Mode::Deterministic, &input).unwrap().len(), n);
        }
    }
    #[test] fn default_frame_shares_blake3_across_variants() {
        let input = Input { context:b"test", payload:b"same input", ..Default::default() };
        let digests = [Variant::Hash1, Variant::Hash2, Variant::Hash3].map(|v| digest(v, Mode::Deterministic, &input).unwrap());
        assert_eq!(&digests[0][..32], &digests[1][..32]);
        assert_eq!(&digests[1][..32], &digests[2][..32]);
        let legacy = [Variant::Hash1, Variant::Hash2, Variant::Hash3].map(|v| digest_with_variant_id(v, Mode::Deterministic, &input, true).unwrap());
        assert_ne!(&legacy[0][..32], &legacy[1][..32]);
        assert_ne!(&legacy[1][..32], &legacy[2][..32]);
    }
    #[test] fn all_four_modes_are_distinct_frames() {
        let payload = b"same";
        let a = Input { payload, ..Default::default() };
        let b = Input { payload, salt:Some(b"s"), ..Default::default() };
        let c = Input { payload, nonce:Some(b"n"), ..Default::default() };
        let d = Input { payload, salt:Some(b"s"), nonce:Some(b"n"), ..Default::default() };
        let frames = [
            frame(Variant::Hash1,Mode::Deterministic,&a).unwrap(),
            frame(Variant::Hash1,Mode::Salted,&b).unwrap(),
            frame(Variant::Hash1,Mode::Nonce,&c).unwrap(),
            frame(Variant::Hash1,Mode::SaltNonce,&d).unwrap(),
        ];
        for i in 0..4 { for j in i+1..4 { assert_ne!(frames[i],frames[j]); } }
    }
    #[test] fn raw_and_multihash_round_trip() {
        let d = vec![7u8; 160];
        let raw = encode_raw(Variant::Hash2,&d).unwrap();
        assert_eq!(decode_raw(&raw).unwrap(),(Variant::Hash2,d.as_slice()));
        let mh = encode_multihash(Variant::Hash2,&d).unwrap();
        assert_eq!(decode_multihash(&mh).unwrap(),(Variant::Hash2,d.as_slice()));
        assert_eq!(&mh[..4], &[0xc2,0x84,0xc4,0x01]);
        let cid = encode_cidv1_raw(Variant::Hash2,&d).unwrap();
        assert_eq!(&cid[..2], &[0x01,0x55]);
        assert_eq!(&cid[2..], mh.as_slice());
    }
    #[test] fn rejects_mode_mismatch_and_bad_length() {
        let input = Input { payload:b"x", salt:Some(b"s"), ..Default::default() };
        assert_eq!(frame(Variant::Hash1,Mode::Nonce,&input),Err(Error::ModeMismatch));
        assert_eq!(encode_raw(Variant::Hash1,&[0;63]),Err(Error::InvalidDigestLength));
    }
    #[test] fn verifies_complete_raw_and_multihash_envelopes() {
        let input = Input { context:b"ctx", payload:b"verify me", ..Default::default() };
        let digest = digest(Variant::Hash1,Mode::Deterministic,&input).unwrap();
        let raw = encode_raw(Variant::Hash1,&digest).unwrap();
        let mh = encode_multihash(Variant::Hash1,&digest).unwrap();
        assert!(verify_raw(Mode::Deterministic,&input,&raw).unwrap());
        assert!(verify_multihash(Mode::Deterministic,&input,&mh).unwrap());
        let mut altered = raw.clone(); *altered.last_mut().unwrap() ^= 1;
        assert!(!verify_raw(Mode::Deterministic,&input,&altered).unwrap());
    }
}
