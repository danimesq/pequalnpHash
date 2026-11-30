// The browser calls the Rust/WASM reference implementation. No hash code lives here.
import init, { hash_bytes } from "./pkg/pequalnp_wasm.js";

const $ = (id) => document.getElementById(id);
const encoder = new TextEncoder();
const modes = ["deterministic", "salted", "nonce", "salt_nonce"];
const DIGEST_BITS = { 1: 512, 2: 1280, 3: 1792 };
const RAW_MARKERS = { 1: "24x1", 2: "24x2", 3: "24x3" };
// CIDv1 content codec 0x55 means raw bytes, not dag-pb.
const CIDV1_VERSION = 1;
const RAW_CODEC = 0x55;

function hexToBytes(value) {
  const clean = value.trim().replace(/^0x/i, "");
  if (clean.length % 2 || !/^[0-9a-f]*$/i.test(clean)) throw new Error("Salt must be even-length hexadecimal.");
  return Uint8Array.from(clean.match(/.{2}/g) || [], (pair) => Number.parseInt(pair, 16));
}
function bytesToHex(bytes) {
  return Array.from(bytes, (byte) => byte.toString(16).padStart(2, "0")).join("");
}
function encodeVarint(value) {
  const bytes = [];
  let n = BigInt(value);
  while (n >= 0x80n) {
    bytes.push(Number((n & 0x7fn) | 0x80n));
    n >>= 7n;
  }
  bytes.push(Number(n));
  return bytes;
}
function concatBytes(...parts) {
  const output = new Uint8Array(parts.reduce((sum, part) => sum + part.length, 0));
  let offset = 0;
  for (const part of parts) { output.set(part, offset); offset += part.length; }
  return output;
}
// RFC 4648 Base32, lowercase alphabet, no padding. Multibase adds the 'b'.
function base32Lower(bytes) {
  const alphabet = "abcdefghijklmnopqrstuvwxyz234567";
  let accumulator = 0, bits = 0, output = "";
  for (const byte of bytes) {
    accumulator = (accumulator << 8) | byte;
    bits += 8;
    while (bits >= 5) {
      bits -= 5;
      output += alphabet[(accumulator >>> bits) & 31];
    }
  }
  if (bits > 0) output += alphabet[(accumulator << (5 - bits)) & 31];
  return output;
}
function cidV1Base32(variant, digest) {
  const multihashCode = 0x310240n + BigInt(variant);
  const multihash = concatBytes(
    Uint8Array.from(encodeVarint(multihashCode)),
    Uint8Array.from(encodeVarint(digest.length)),
    digest
  );
  const cid = concatBytes(
    Uint8Array.from(encodeVarint(CIDV1_VERSION)),
    Uint8Array.from(encodeVarint(RAW_CODEC)),
    multihash
  );
  return "b" + base32Lower(cid);
}
function updateMode() {
  const mode = $("mode").value;
  $("saltRow").classList.toggle("hidden", !["salted", "salt_nonce"].includes(mode));
  $("nonceRow").classList.toggle("hidden", !["nonce", "salt_nonce"].includes(mode));
}
function randomSalt() {
  $("salt").value = bytesToHex(crypto.getRandomValues(new Uint8Array(32)));
}
function selectedOptionalBytes(id, enabled, isHex = false) {
  if (!enabled) return undefined;
  const value = $(id).value;
  return isHex ? hexToBytes(value) : encoder.encode(value);
}

// Keep the digest separate from its presentation. Changing the output format
// re-encodes this exact digest and never recomputes a salted/nonce-based hash.
let wasmReady = false;
let lastDigest = null;
let lastVariant = null;
let completeOutput = "";
const generateButton = $("generate");
generateButton.disabled = true;

function renderOutput() {
  if (!lastDigest || lastVariant === null) return;
  const format = $("format").value;
  if (format === "raw") {
    // Human-readable marker + hexadecimal digest. The marker is literal ASCII.
    completeOutput = RAW_MARKERS[lastVariant] + bytesToHex(lastDigest);
  } else {
    // CIDv1 binary structure rendered as Multibase base32-lowercase.
    completeOutput = cidV1Base32(lastVariant, lastDigest);
  }
  renderOutputView();
  $("copy").disabled = false;
  $("status").textContent = `Digest: ${DIGEST_BITS[lastVariant].toLocaleString()} bits. Output: ${format === "raw" ? "Raw envelope (visible 24xN marker)" : "CIDv1 / raw codec / base32"}.`;
}

function renderOutputView() {
  const truncated = $("displayMode").value === "truncated";
  const keep = 24;
  const value = truncated && completeOutput.length > keep * 2 + 1
    ? `${completeOutput.slice(0, keep)}…${completeOutput.slice(-keep)}`
    : completeOutput;
  $("output").value = value;
  $("output").dataset.truncated = String(truncated && value !== completeOutput);
}

try {
  await init();
  wasmReady = true;
  generateButton.disabled = false;
  $("status").textContent = "Rust/WASM loaded locally. All three compositions are ready.";
} catch (error) {
  generateButton.disabled = true;
  $("status").textContent = `WASM unavailable: ${error.message}. The site build must publish ./pkg/pequalnp_wasm.js and its .wasm binary.`;
}

$("mode").addEventListener("change", updateMode);
$("randomSalt").addEventListener("click", randomSalt);
$("format").addEventListener("change", renderOutput);
$("displayMode").addEventListener("change", renderOutputView);
generateButton.addEventListener("click", () => {
  $("output").value = "";
  completeOutput = "";
  $("copy").disabled = true;
  lastDigest = null;
  lastVariant = null;
  if (!wasmReady) return;
  try {
    const mode = $("mode").value;
    if (!modes.includes(mode)) throw new Error("Unknown operation mode.");
    const hasSalt = ["salted", "salt_nonce"].includes(mode);
    const hasNonce = ["nonce", "salt_nonce"].includes(mode);
    const salt = selectedOptionalBytes("salt", hasSalt, true) || new Uint8Array();
    const nonce = selectedOptionalBytes("nonce", hasNonce) || new Uint8Array();
    const variant = Number($("variant").value);
    // Ask WASM for the digest only. Output encodings are presentation layers.
    lastDigest = hash_bytes(
      variant, mode, encoder.encode($("context").value),
      encoder.encode($("payload").value), salt, hasSalt, nonce, hasNonce, "digest"
    );
    lastVariant = variant;
    renderOutput();
  } catch (error) {
    $("status").textContent = `Hash failed: ${error.message}`;
  }
});
$("copy").addEventListener("click", async () => {
  // Always copy the complete canonical output, never the abbreviated preview.
  await navigator.clipboard.writeText(completeOutput);
  $("status").textContent = `Complete output copied (${completeOutput.length.toLocaleString()} characters).`;
});
updateMode();
