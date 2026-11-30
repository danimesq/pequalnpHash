# 🌈 Skein provider contract

The browser app currently has no selected Skein npm dependency. Do not substitute the old `mtns-skein-hash-js` package without proving that it implements all required parameter sets: its published API documents a fixed string-oriented helper and does not establish Skein-512-512 or Skein-1024-1024 support.

A provider must expose a browser-safe API equivalent to:

```js
async function skein(inputBytes, stateBits, outputBits) {
  // Return Uint8Array with exactly outputBits / 8 bytes.
}
```

Required calls:
- `skein(message, 256, 256)`
- `skein(message, 512, 512)`
- `skein(message, 1024, 1024)`

Acceptance criteria:
1. Runs in modern browsers without Node built-ins or native addons.
2. Is loaded from a pinned external npm CDN URL, not copied into this repository.
3. Exposes the exact Skein 1.3 variants and digest lengths above.
4. Passes official Skein 1.3 known-answer vectors, including Skein-1024-1024.
5. Has a compatible license and an auditable upstream source.
6. Includes independent cross-checks before the UI enables generation.

Until all criteria pass, the UI must remain fail-closed. A partial BLAKE3/SHA3 result is never a pequalnpHash digest.
