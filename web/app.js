// The browser calls the Rust/WASM reference implementation. No hash code lives here.
import init, { hash_bytes, encode_digest } from "./pkg/pequalnp_wasm.js";

const $ = (id) => document.getElementById(id);
const encoder = new TextEncoder();
const modes = ["deterministic", "salted", "nonce", "salt_nonce"];
const DIGEST_BITS = { 1: 512, 2: 1280, 3: 1792 };
const DIGEST_PARTS = {
  1: [
    { name: "BLAKE3-256", bits: 256, start: 0, end: 256, color: "part-a" },
    { name: "Skein-256-256", bits: 256, start: 256, end: 512, color: "part-b" }
  ],
  2: [
    { name: "BLAKE3-256", bits: 256, start: 0, end: 256, color: "part-a" },
    { name: "Skein-512-512", bits: 512, start: 256, end: 768, color: "part-b" },
    { name: "SHA3-512", bits: 512, start: 768, end: 1280, color: "part-c" }
  ],
  3: [
    { name: "BLAKE3-256", bits: 256, start: 0, end: 256, color: "part-a" },
    { name: "SHA3-512", bits: 512, start: 256, end: 768, color: "part-b" },
    { name: "Skein-1024-1024", bits: 1024, start: 768, end: 1792, color: "part-c" }
  ]
};

function hexToBytes(value) {
  const clean = value.trim().replace(/^0x/i, "");
  if (clean.length % 2 || !/^[0-9a-f]*$/i.test(clean)) throw new Error("Salt must be even-length hexadecimal.");
  return Uint8Array.from(clean.match(/.{2}/g) || [], (pair) => Number.parseInt(pair, 16));
}
function bytesToHex(bytes) {
  return Array.from(bytes, (byte) => byte.toString(16).padStart(2, "0")).join("");
}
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
function cidV1Base32(cidBytes) {
  return "b" + base32Lower(cidBytes);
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
let lastDigest = null;
let lastVariant = null;
let completeOutput = "";
let selectedPart = null;
let hasGenerated = false;
const generateButton = $("generate");
generateButton.disabled = true;

function setSelectedPart(index) {
  selectedPart = selectedPart === index ? null : index;
  renderOutputView();
}

function renderLegend(parts) {
  const legend = $("componentLegend");
  legend.replaceChildren();
  parts.forEach((part, index) => {
    const item = document.createElement("button");
    item.type = "button";
    item.className = `legend-item ${part.color}${selectedPart === index ? " selected" : ""}`;
    item.setAttribute("aria-pressed", String(selectedPart === index));
    item.textContent = `${part.name} · ${part.bits} bits · [${part.start}, ${part.end})`;
    item.addEventListener("click", () => setSelectedPart(index));
    legend.append(item);
  });
}

function renderOutput() {
  if (!lastDigest || lastVariant === null) return;
  const format = $("format").value;
  selectedPart = null;
  if (format === "raw") {
    const rawEnvelope = encode_digest(lastVariant, lastDigest, "raw");
    const marker = new TextDecoder().decode(rawEnvelope.slice(0, 4));
    completeOutput = marker + bytesToHex(rawEnvelope.slice(4));
  } else {
    completeOutput = cidV1Base32(encode_digest(lastVariant, lastDigest, "cidv1"));
  }
  renderOutputView();
  $("copy").disabled = false;
  $("status").textContent = `Digest: ${DIGEST_BITS[lastVariant].toLocaleString()} bits. Output: ${format === "raw" ? "Raw envelope (visible 24xN marker)" : "CIDv1 / raw codec / base32"}.`;
}

function renderOutputView() {
  const output = $("output");
  const legend = $("componentLegend");
  const help = $("markHelp");
  output.replaceChildren();
  if (!completeOutput) {
    output.textContent = "Generated output appears here.";
    legend.classList.add("hidden");
    help.classList.add("hidden");
    return;
  }

  const isRaw = $("format").value === "raw";
  const isTruncated = $("displayMode").value === "truncated";
  const canMark = isRaw && !isTruncated && $("showLegend").checked && lastVariant !== null;

  if (isTruncated && completeOutput.length > 49) {
    output.textContent = `${completeOutput.slice(0, 24)}…${completeOutput.slice(-24)}`;
  } else if (canMark) {
    const marker = document.createElement("span");
    marker.className = "raw-marker";
    marker.textContent = completeOutput.slice(0, 4);
    output.append(marker);

    let hexOffset = 4;
    DIGEST_PARTS[lastVariant].forEach((part, index) => {
      const hexLength = part.bits / 4;
      const segment = document.createElement("button");
      segment.type = "button";
      segment.className = `digest-part ${part.color}${selectedPart === index ? " selected" : ""}`;
      segment.textContent = completeOutput.slice(hexOffset, hexOffset + hexLength);
      segment.setAttribute("aria-label", `${part.name}, ${part.bits} bits, digest bit range ${part.start} to ${part.end}. Click to highlight.`);
      segment.setAttribute("aria-pressed", String(selectedPart === index));
      segment.addEventListener("click", () => setSelectedPart(index));
      output.append(segment);
      hexOffset += hexLength;
    });
    renderLegend(DIGEST_PARTS[lastVariant]);
  } else {
    output.textContent = completeOutput;
  }

  const showLegend = canMark;
  legend.classList.toggle("hidden", !showLegend);
  help.classList.toggle("hidden", !showLegend);
  if (selectedPart !== null && showLegend) {
    const part = DIGEST_PARTS[lastVariant][selectedPart];
    $("status").textContent = `Marked ${part.name}: ${part.bits} bits, digest range [${part.start}, ${part.end}).`;
  }
  output.dataset.truncated = String(isTruncated);
}

// Recompute only when the user changes the composition after a successful generation.
// Current form values (including the same salt and nonce) are reused.
function generateDigest() {
  if (!wasmReady) return;
  try {
    const mode = $("mode").value;
    if (!modes.includes(mode)) throw new Error("Unknown operation mode.");
    const hasSalt = ["salted", "salt_nonce"].includes(mode);
    const hasNonce = ["nonce", "salt_nonce"].includes(mode);
    const salt = selectedOptionalBytes("salt", hasSalt, true) || new Uint8Array();
    const nonce = selectedOptionalBytes("nonce", hasNonce) || new Uint8Array();
    const variant = Number($("variant").value);
    lastDigest = hash_bytes(
      variant, mode, encoder.encode($("context").value),
      encoder.encode($("payload").value), salt, hasSalt, nonce, hasNonce, "digest"
    );
    lastVariant = variant;
    hasGenerated = true;
    renderOutput();
  } catch (error) {
    lastDigest = null;
    lastVariant = null;
    completeOutput = "";
    $("output").textContent = "Generation failed.";
    $("copy").disabled = true;
    $("status").textContent = `Hash failed: ${error.message}`;
  }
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
$("showLegend").addEventListener("change", renderOutputView);
generateButton.addEventListener("click", () => {
  hasGenerated = false;
  $("output").replaceChildren();
  completeOutput = "";
  selectedPart = null;
  $("copy").disabled = true;
  lastDigest = null;
  lastVariant = null;
  generateDigest();
});
$("variant").addEventListener("change", () => {
  if (hasGenerated) generateDigest();
});
$("copy").addEventListener("click", async () => {
  await navigator.clipboard.writeText(completeOutput);
  $("status").textContent = `Complete output copied (${completeOutput.length.toLocaleString()} characters).`;
});
updateMode();
