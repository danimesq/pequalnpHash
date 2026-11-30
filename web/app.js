// UI and binary-format primitives. Hash generation fails closed until a
// verified Skein provider for all exact variants is integrated and tested.
const $ = (id) => document.getElementById(id);
const modes = {deterministic:[false,false],salted:[true,false],nonce:[false,true],salt_nonce:[true,true]};
function updateMode(){const [salt,nonce]=modes[$("mode").value];$("saltRow").classList.toggle("hidden",!salt);$("nonceRow").classList.toggle("hidden",!nonce);}
function randomSalt(){const bytes=crypto.getRandomValues(new Uint8Array(32));$("salt").value=[...bytes].map(x=>x.toString(16).padStart(2,"0")).join("");}
function hexToBytes(value){const s=value.trim().replace(/^0x/i,"");if(s.length%2||!/^[0-9a-f]*$/i.test(s))throw Error("Salt must be even-length hexadecimal bytes.");return Uint8Array.from(s.match(/.{2}/g)||[],x=>parseInt(x,16));}
function encodeVarint(value){if(!Number.isSafeInteger(value)||value<0)throw Error("Invalid varint");let n=BigInt(value),out=[];while(n>=128n){out.push(Number(n&127n)|128);n>>=7n;}out.push(Number(n));return Uint8Array.from(out);}
function concatBytes(...parts){const out=new Uint8Array(parts.reduce((n,p)=>n+p.length,0));let at=0;for(const p of parts){out.set(p,at);at+=p.length;}return out;}
function bytesToHex(bytes){return [...bytes].map(x=>x.toString(16).padStart(2,"0")).join("");}
$("mode").addEventListener("change",updateMode);$("randomSalt").addEventListener("click",randomSalt);
$("generate").addEventListener("click",()=>{$("output").value="";$("copy").disabled=true;$("status").textContent="Blocked: no verified Skein provider. No partial digest was generated.";});
$("copy").addEventListener("click",async()=>{await navigator.clipboard.writeText($("output").value);$("status").textContent="Complete output copied.";});
updateMode();
export {encodeVarint,concatBytes,bytesToHex,hexToBytes};
