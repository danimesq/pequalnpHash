// Pinned npm packages are fetched directly from esm.sh at runtime.
// No vendored cryptographic code or local node_modules are required.
import { blake3 } from "https://esm.sh/@noble/hashes@1.8.0/blake3";
import { sha3_512 } from "https://esm.sh/@noble/hashes@1.8.0/sha3";

const $ = (id) => document.getElementById(id);
const modes = {deterministic:[false,false],salted:[true,false],nonce:[false,true],salt_nonce:[true,true]};
const VARIANTS = {
  1: {code:0x310241, digestBytes:64, marker:"24x1"},
  2: {code:0x310242, digestBytes:160, marker:"24x2"},
  3: {code:0x310243, digestBytes:224, marker:"24x3"},
};

function updateMode(){const [salt,nonce]=modes[$("mode").value];$("saltRow").classList.toggle("hidden",!salt);$("nonceRow").classList.toggle("hidden",!nonce);}
function randomSalt(){const bytes=crypto.getRandomValues(new Uint8Array(32));$("salt").value=bytesToHex(bytes);}
function hexToBytes(value){const s=value.trim().replace(/^0x/i,"");if(s.length%2||!/^[0-9a-f]*$/i.test(s))throw Error("Salt must be even-length hexadecimal bytes.");return Uint8Array.from(s.match(/.{2}/g)||[],x=>parseInt(x,16));}
function encodeVarint(value){if(!Number.isSafeInteger(value)||value<0)throw Error("Invalid varint");let n=BigInt(value),out=[];while(n>=128n){out.push(Number(n&127n)|128);n>>=7n;}out.push(Number(n));return Uint8Array.from(out);}
function concatBytes(...parts){const out=new Uint8Array(parts.reduce((n,p)=>n+p.length,0));let at=0;for(const p of parts){out.set(p,at);at+=p.length;}return out;}
function bytesToHex(bytes){return [...bytes].map(x=>x.toString(16).padStart(2,"0")).join("");}
function encodeRaw(variant,digest){const spec=VARIANTS[variant];if(!spec||digest.length!==spec.digestBytes)throw Error("Variant or digest length mismatch.");return concatBytes(new TextEncoder().encode(spec.marker),digest);}
function encodeMultihash(variant,digest){const spec=VARIANTS[variant];if(!spec||digest.length!==spec.digestBytes)throw Error("Variant or digest length mismatch.");return concatBytes(encodeVarint(spec.code),encodeVarint(digest.length),digest);}

// The npm modules are loaded and smoke-tested, but no final digest is emitted
// until a vetted Skein implementation for all three exact configurations is
// available and passes official Skein 1.3 known-answer tests.
try {
  const smokeInput = new Uint8Array();
  if (blake3(smokeInput).length !== 32 || sha3_512(smokeInput).length !== 64) {
    throw new Error("Unexpected BLAKE3/SHA3 output size.");
  }
  $("status").textContent = "BLAKE3-256 and SHA3-512 loaded from npm CDN. Waiting for a verified Skein provider.";
} catch (error) {
  $("status").textContent = `External hash library failed to load: ${error.message}`;
}

$("mode").addEventListener("change",updateMode);
$("randomSalt").addEventListener("click",randomSalt);
$("generate").addEventListener("click",()=>{
  $("output").value="";
  $("copy").disabled=true;
  $("status").textContent="Blocked: no verified Skein-256/512/1024 provider. No partial digest was generated.";
});
$("copy").addEventListener("click",async()=>{await navigator.clipboard.writeText($("output").value);$("status").textContent="Complete output copied.";});
updateMode();
export {encodeVarint,concatBytes,bytesToHex,hexToBytes,encodeRaw,encodeMultihash,VARIANTS};
