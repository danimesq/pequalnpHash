# 🌈 Browser application

Static browser app; no package.json, lockfile, build step, or local node_modules. Runtime dependencies are pinned npm CDN modules.

BLAKE3-256 and SHA3-512 have browser-compatible npm distributions. **Skein provider is not yet selected or verified** for all required variants (Skein-256-256, Skein-512-512, Skein-1024-1024). The UI fails closed and will not output a partial digest. A provider must pass official Skein 1.3 known-answer vectors before integration.

Serve this directory with any static HTTP server or publish via GitHub Pages. Network access is required for external CDN modules. Do not paste secrets into an untrusted origin. This is experimental software.
