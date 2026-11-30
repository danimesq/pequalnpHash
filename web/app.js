// The browser calls the Rust/WASM reference implementation. No hash code lives here.
import init, { hash_bytes } from "./pkg/pequalnp_wasm.js";

const $ = (id) => document.getElementById(id);
const encoder = new TextEncoder();
const modes = ["deterministic", "salted", "nonce", "salt_nonce"];
const DIGEST_BITS = { 1: 512, 2: 1280, 3: 1792 };

function hexToBytes(value) {
  const clean = value.trim().replace(/^0x/i, "");
  if (clean.length % 2 || !/^[0-9a-f]*$/i.test(clean)) throw new Error("Salt must be even-length hexadecimal.");
  return Uint8Array.from(clean.match(/.{2}/g) || [], (pair) => Number.parseInt(pair, 16));
}
function bytesToHex(bytes) {
  return Array.from(bytes, (byte) => byte.toString(16).padStart(2, "0")).join("");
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

let wasmReady = false;
const generateButton = $("generate");
generateButton.disabled = true;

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
generateButton.addEventListener("click", () => {
  $("output").value = "";
  $("copy").disabled = true;
  if (!wasmReady) return;
  try {
    const mode = $("mode").value;
    if (!modes.includes(mode)) throw new Error("Unknown mode.");
    const hasSalt = ["salted", "salt_nonce"].includes(mode);
    const hasNonce = ["nonce", "salt_nonce"].includes(mode);
    const salt = selectedOptionalBytes("salt", hasSalt, true) || new Uint8Array();
    const nonce = selectedOptionalBytes("nonce", hasNonce) || new Uint8Array();
    const variant = Number($("variant").value);
    const result = hash_bytes(
      variant, mode, encoder.encode($("context").value),
      encoder.encode($("payload").value), salt, hasSalt, nonce, hasNonce, $("format").value
    );
    $("output").value = bytesToHex(result);
    $("copy").disabled = false;
    $("status").textContent = `Digest: ${DIGEST_BITS[variant].toLocaleString()} bits. Complete encoded envelope: ${(result.length * 8).toLocaleString()} bits.`;
  } catch (error) {
    $("status").textContent = `Hash failed: ${error.message}`;
  }
});
$("copy").addEventListener("click", async () => {
  await navigator.clipboard.writeText($("output").value);
  $("status").textContent = "Complete output copied.";
});
updateMode();
