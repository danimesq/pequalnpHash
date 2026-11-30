// The browser calls the Rust/WASM reference implementation. No hash code lives here.
// Load generated bindings inside the guarded initializer so import failures are reported in the UI.
let init, hash_bytes, encode_digest, prepare_frame_bytes, hash_component_bytes;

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
    { name: "SHA3-512", bits: 512, start: 256, end: 768, color: "part-b" },
    { name: "Skein-512-512", bits: 512, start: 768, end: 1280, color: "part-c" }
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
  // Color controls and explanatory captions only apply to the Raw envelope.
  $("componentColorControl").classList.toggle("hidden", !isRaw);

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
// The original message bytes are reused directly.
function formatDuration(milliseconds) {
  if (milliseconds < 1) return (milliseconds * 1000).toFixed(2) + " µs";
  if (milliseconds >= 1000) return (milliseconds / 1000).toFixed(3) + " s";
  return milliseconds.toFixed(3) + " ms";
}

function renderTimingRows(rows, total) {
  const container = $("timingResults");
  container.replaceChildren();
  for (const row of rows) {
    const line = document.createElement("div");
    line.className = "timing-row";
    const name = document.createElement("span"); name.textContent = row.name;
    const value = document.createElement("strong"); value.textContent = formatDuration(row.duration);
    line.append(name, value); container.append(line);
  }
  const line = document.createElement("div"); line.className = "timing-row timing-total";
  const name = document.createElement("span"); name.textContent = "Total generation";
  const value = document.createElement("strong"); value.textContent = formatDuration(total);
  line.append(name, value); container.append(line);
  $("timingPanel").classList.remove("hidden");
}

function generateDigest() {
  if (!wasmReady) return;
  try {
    const mode = $("mode").value;
    if (!modes.includes(mode)) throw new Error("Unknown operation mode.");
    const hasSalt = ["salted", "salt_nonce"].includes(mode);
    const hasNonce = ["nonce", "salt_nonce"].includes(mode);
    const salt = selectedOptionalBytes("salt", hasSalt, true) || new Uint8Array();
    const nonce = selectedOptionalBytes("nonce", hasNonce) || new Uint8Array();
    const context = encoder.encode($("context").value);
    const payload = encoder.encode($("payload").value);
    const variant = Number($("variant").value);

    // Keep the normative, previously working full-digest path authoritative.
    // Profiling is observational: a timing failure must never prevent generation.
    const totalStart = performance.now();
    const hashArgs = [variant, mode, context, payload, salt, hasSalt, nonce, hasNonce, "digest"];
    lastDigest = hash_bytes(...hashArgs);
    const totalDuration = performance.now() - totalStart;

    try {
      const frameArgs = [variant, mode, context, payload, salt, hasSalt, nonce, hasNonce];
      const framed = prepare_frame_bytes(...frameArgs);
      const timings = [], components = [];
      const names = DIGEST_PARTS[variant].map((part) => part.name);
      for (let index = 0; index < names.length; index++) {
        const start = performance.now();
        components.push(hash_component_bytes(variant, index, framed));
        timings.push({ name: names[index], duration: performance.now() - start });
      }

      // Guard against timing helpers silently measuring a different composition.
      const profiledDigest = new Uint8Array(
        components.reduce((all, bytes) => all.concat(Array.from(bytes)), [])
      );
      const matches = profiledDigest.length === lastDigest.length &&
        profiledDigest.every((byte, index) => byte === lastDigest[index]);
      if (!matches) throw new Error("Profiled components differ from the reference digest.");
      renderTimingRows(timings, totalDuration);
    } catch (timingError) {
      $("timingPanel").classList.add("hidden");
      console.warn("Component timing unavailable; reference digest was generated successfully.", timingError);
    }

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


function readVarint(bytes, state) {
  const start = state.offset;
  let value = 0n, shift = 0n;
  while (state.offset < bytes.length && state.offset - start < 10) {
    const byte = bytes[state.offset++];
    if (shift >= 64n || (shift === 63n && byte > 1)) throw new Error("Varint exceeds 64 bits.");
    value |= BigInt(byte & 127) << shift;
    if ((byte & 128) === 0) {
      const encoded = [];
      let n = value;
      while (n >= 128n) { encoded.push(Number((n & 127n) | 128n)); n >>= 7n; }
      encoded.push(Number(n));
      const actual = Array.from(bytes.slice(start, state.offset));
      if (encoded.length !== actual.length || encoded.some((v, i) => v !== actual[i])) throw new Error("Non-canonical varint.");
      return value;
    }
    shift += 7n;
  }
  throw new Error("Invalid or truncated varint.");
}
function base32Decode(value) {
  if (value !== value.toLowerCase()) throw new Error("CID base32 must be lowercase.");
  const alphabet = "abcdefghijklmnopqrstuvwxyz234567";
  let acc = 0, bits = 0;
  const out = [];
  for (const char of value.toLowerCase()) {
    const digit = alphabet.indexOf(char);
    if (digit < 0) throw new Error("CID must use unpadded base32-lowercase.");
    acc = (acc << 5) | digit; bits += 5;
    if (bits >= 8) { bits -= 8; out.push((acc >>> bits) & 255); acc &= (1 << bits) - 1; }
  }
  if (bits > 0 && (acc & ((1 << bits) - 1)) !== 0) throw new Error("Invalid base32 padding bits.");
  return Uint8Array.from(out);
}
function parseReference(value) {
  const text = value.trim();
  if (/^24x[123]/.test(text)) {
    const match = text.match(/^(24x[123])([0-9a-f]+)$/i);
    if (!match) throw new Error("Malformed Raw envelope. Expected 24xN followed by hexadecimal digest bytes.");
    const variant = Number(match[1].slice(-1));
    const digest = hexToBytes(match[2]);
    if (digest.length !== DIGEST_BITS[variant] / 8) throw new Error("Raw digest length conflicts with its marker.");
    return { variant, digest, format: "Raw" };
  }
  if (!text.startsWith("b")) throw new Error("Unsupported encoding. Use Raw 24xN or CIDv1 Base32 beginning with b.");
  const cid = base32Decode(text.slice(1)), state = { offset: 0 };
  const version = readVarint(cid, state), codec = readVarint(cid, state);
  if (version !== 1n) throw new Error("CID is not CIDv1.");
  if (codec !== 85n) throw new Error("CID content codec is not raw (0x55).");
  const code = readVarint(cid, state), length = readVarint(cid, state);
  const byCode = { 0x310241: 1, 0x310242: 2, 0x310243: 3 };
  const variant = byCode[Number(code)];
  if (!variant) throw new Error("Unknown Multihash code. No supported pequalnpHash version identified.");
  if (length !== BigInt(DIGEST_BITS[variant] / 8)) throw new Error("Multihash length conflicts with the identified version.");
  if (cid.length - state.offset !== Number(length)) throw new Error("CID is truncated or contains trailing bytes.");
  return { variant, digest: cid.slice(state.offset), format: "CIDv1" };
}
function setActiveTab(tab) {
  const entries = [["Generate","generatePanel","tabGenerate"],["Detect","detectPanel","tabDetect"],["Identify","identifyPanel","tabIdentify"]];
  for (const [name,panel,button] of entries) {
    const active = name === tab;
    $(panel).classList.toggle("hidden", !active);
    $(button).classList.toggle("active", active);
    $(button).setAttribute("aria-selected", String(active));
  }
}
$("tabGenerate").addEventListener("click", () => setActiveTab("Generate"));
$("tabDetect").addEventListener("click", () => setActiveTab("Detect"));
$("tabIdentify").addEventListener("click", () => setActiveTab("Identify"));
function updateDetectMode() {
  const mode = $("detectMode").value;
  $("detectSaltRow").classList.toggle("hidden", !["salted","salt_nonce"].includes(mode));
  $("detectNonceRow").classList.toggle("hidden", !["nonce","salt_nonce"].includes(mode));
}
$("detectMode").addEventListener("change", updateDetectMode);
$("runIdentify").addEventListener("click", () => {
  const result = $("identifyResult");
  try {
    const parsed = parseReference($("identifyInput").value);
    result.textContent = "Identified pequalnpHash" + parsed.variant + " · " + DIGEST_BITS[parsed.variant].toLocaleString() + "-bit digest · " + parsed.format + ". Metadata and digest length are consistent.";
    result.classList.remove("error");
  } catch (error) {
    result.textContent = "Could not identify version: " + error.message;
    result.classList.add("error");
  }
});
$("runDetect").addEventListener("click", () => {
  const result = $("detectResult");
  try {
    if (!wasmReady) throw new Error("Rust/WASM module is not ready.");
    const reference = parseReference($("detectReference").value);
    const variant = reference.variant, mode = $("detectMode").value;
    const hasSalt = ["salted","salt_nonce"].includes(mode), hasNonce = ["nonce","salt_nonce"].includes(mode);
    const salt = selectedOptionalBytes("detectSalt", hasSalt, true);
    const nonce = selectedOptionalBytes("detectNonce", hasNonce);
    if (hasSalt && !salt) throw new Error("The original salt is required.");
    if (hasNonce && !nonce) throw new Error("The original nonce is required.");
    const detectContext = encoder.encode($("detectContext").value);
    const detectPayload = encoder.encode($("detectPayload").value);
    const detectArgs = [variant, mode, detectContext, detectPayload, salt || new Uint8Array(), hasSalt,
      nonce || new Uint8Array(), hasNonce, "digest"];
    const actual = hash_bytes(...detectArgs);
    const parts = DIGEST_PARTS[variant].map((part) => {
      const from = part.start / 8, to = part.end / 8;
      const expected = reference.digest.slice(from, to), candidate = actual.slice(from, to);
      const same = expected.length === candidate.length && expected.every((b,i) => b === candidate[i]);
      return { ...part, same };
    });
    const fullMatch = parts.every((part) => part.same);
    result.replaceChildren();
    const heading = document.createElement("strong");
    heading.textContent = fullMatch ? "Complete pequalnpHash" + variant + " digest matches." : "Component comparison complete. Full digest differs.";
    result.append(heading);
    const list = document.createElement("ul");
    for (const part of parts) {
      const item = document.createElement("li");
      item.className = part.same ? "match" : "mismatch";
      item.textContent = part.name + ": " + (part.same ? "MATCH" : "DIFFERENT") + " · " + part.bits + " bits · [" + part.start + ", " + part.end + ")";
      list.append(item);
    }
    result.append(list);
    const note = document.createElement("p");
    note.textContent = fullMatch
      ? "The candidate reproduces every component for the supplied message bytes."
      : parts.some((part) => part.same)
        ? "Partial component match detected. This is consistent with a component-level collision, but does not establish intent or prove a practical attack."
        : "No component matched. The candidate does not reproduce any complete component digest.";
    result.append(note);
    result.classList.remove("error");
  } catch (error) {
    result.textContent = "Comparison failed: " + error.message;
    result.classList.add("error");
  }
});
$("runDetect").disabled = true;

try {
  // Bust stale GitHub Pages/browser caches when the generated WASM bindings change.
  const wasmModuleUrl = new URL("./pkg/pequalnp_wasm.js", import.meta.url);
  wasmModuleUrl.searchParams.set("v", "hash2-sha3-order-2");
  const wasm = await import(wasmModuleUrl.href);
  init = wasm.default;
  hash_bytes = wasm.hash_bytes;
  encode_digest = wasm.encode_digest;
  prepare_frame_bytes = wasm.prepare_frame_bytes;
  hash_component_bytes = wasm.hash_component_bytes;
  if (!prepare_frame_bytes || !hash_component_bytes) {
    throw new Error("The deployed WASM package is outdated: component timing exports are missing.");
  }
  await init();
  wasmReady = true;
  generateButton.disabled = false;
  $("runDetect").disabled = false;
  $("status").textContent = "Rust/WASM loaded locally. All three compositions are ready.";
} catch (error) {
  generateButton.disabled = true;
  $("status").textContent = `WASM unavailable: ${error.message || error}. Check the Network panel for ./pkg/pequalnp_wasm.js and ./pkg/pequalnp_wasm_bg.wasm; reload after the deployment finishes.`;
}

$("mode").addEventListener("change", updateMode);
$("randomSalt").addEventListener("click", randomSalt);
$("format").addEventListener("change", () => {
  // Keep Raw-only controls in sync even before the first digest is generated.
  $("componentColorControl").classList.toggle("hidden", $("format").value !== "raw");
  renderOutput();
});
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
// Copy the complete generated value, not the shortened or colorized presentation.
async function copyTextToClipboard(value) {
  // The Clipboard API requires a secure context and may be unavailable in embedded browsers.
  if (navigator.clipboard && window.isSecureContext) {
    try {
      await navigator.clipboard.writeText(value);
      return;
    } catch (error) {
      // Fall through to the legacy selection-based copy method.
    }
  }

  // Compatibility fallback for browsers/webviews without Clipboard API access.
  const textarea = document.createElement("textarea");
  textarea.value = value;
  textarea.setAttribute("readonly", "");
  textarea.style.position = "fixed";
  textarea.style.top = "0";
  textarea.style.left = "-9999px";
  textarea.style.opacity = "0";
  document.body.append(textarea);
  textarea.focus();
  textarea.select();
  textarea.setSelectionRange(0, textarea.value.length);

  let copied = false;
  try {
    copied = document.execCommand("copy");
  } finally {
    textarea.remove();
  }
  if (!copied) {
    throw new Error("Clipboard access was denied by this browser. Select and copy the output manually.");
  }
}

$("copy").addEventListener("click", async () => {
  if (!completeOutput) return;
  const button = $("copy");
  button.disabled = true;
  try {
    await copyTextToClipboard(completeOutput);
    $("status").textContent = `Complete output copied (${completeOutput.length.toLocaleString()} characters).`;
  } catch (error) {
    $("status").textContent = `Copy failed: ${error.message || error}`;
  } finally {
    button.disabled = false;
  }
});
updateMode();
updateDetectMode();
