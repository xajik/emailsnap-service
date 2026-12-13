# EmailSnap security model

## Data handling
- **No content storage.** An inbound email, its attachments, extracted text and the summary live only in
  the memory of one Worker invocation. There is no R2 bucket, queue, Durable Object or database column
  that holds them. The reply is sent and the invocation ends.
- **D1 stores metadata only:** Firebase uid, filename pattern, summary flag, verified sender addresses,
  HMAC hashes of one-time codes, daily counters. Account deletion removes all of it.
- **Logs are metadata only** (`util::log_meta`); `invocation_logs` is disabled. Never log content.

## Authentication & access
- Web API: every `/api/*` route except `/api/health` requires a Firebase ID token, verified in Rust
  (`crates/core/src/jwt.rs`): RS256 signature against Google's securetoken JWKS, `aud`, `iss`, `exp`,
  `iat`, `sub`. `alg: none`/HS256 are refused. Only `/api/*` reaches the Worker; the rest is static.
- State-changing requests with a foreign `Origin` are refused. Bearer tokens (not cookies) are used.
- Rate limiting binding on IP and uid; per-user daily caps; verification-code cooldown, expiry and
  attempt limit; codes are stored as HMAC-SHA256 and compared in constant time.
- Inbound mail is processed only if (1) Cloudflare's **first** `Authentication-Results` field, with
  authserv-id `mx.cloudflare.net`, reports `dmarc=pass`, and (2) the DMARC-aligned `From` address is a
  verified sender of an account. Replies go only to that address. Automated mail is dropped.
- D1 and the `AI`, `EMAIL` bindings are private to the Worker; there are no public buckets.
  Secrets (`CODE_HMAC_KEY`) are Wrangler secrets, never committed.

## Hostile content
- **Attachments:** allowlist PDF/PNG/JPEG/WebP/TIFF by magic bytes (never by name or declared type),
  size (5 MB per file), page (10 per PDF) and pixel limits. PDFs are rejected if they carry JavaScript, launch/open actions, embedded
  files, rich media, XFA, forms submission, encryption, or obfuscated names of these (both a raw scan and
  a structural scan that sees inside object streams). Files are never executed or unpacked.
- **Prompt injection:** heuristics on body and extracted text (including hidden Unicode), then a model
  classifier that fails closed, then spotlighting with a random per-request boundary. The model has no
  tools or network access and must return a strict JSON shape. Its output only ever becomes (a) a filename
  stem passed through a strict sanitizer and (b) a plain-text summary with links defanged. Recipients,
  subjects, headers and attachment bytes never come from the model.
- **Limits you should know:** there is **no antivirus engine** in Workers. Defence is the narrow
  allowlist plus structural validation, so a novel exploit in a PDF/image *viewer* on the recipient's
  device is not detected. Prompt-injection screening is probabilistic; the design limits the damage
  (misleading file name or summary sent only to the verified owner), but cannot make it zero.
