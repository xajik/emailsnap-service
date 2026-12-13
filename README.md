# EmailSnap

Email a document (PDF or photo) to `review@emailsnap.app` from an address you verified and get it back
**renamed with your own pattern** — for example `name_surname_medical_condition_dd-mm-yyyy` — plus an
optional summary. Nothing is stored: the email is processed in memory and gone after the reply.

Runs entirely on Cloudflare: Email Routing (inbound), Email Sending (replies), Workers AI (OCR,
summary, injection screening), D1 (accounts/settings only), Workers static assets (web app).
Sign-in is Firebase Authentication (Google or email + password).

The previous AWS/Python implementation lives on the `feat/aws` branch.

## Layout
| Path | What |
|---|---|
| `crates/core` | Pure Rust logic with unit tests: filename pattern engine, sanitizers, attachment gate, injection heuristics, prompts, Firebase JWT verification, auth-result parsing |
| `crates/worker` | `workers-rs` Worker: `email()` pipeline + `/api/*` |
| `web/` | React + Firebase Auth SPA |
| `migrations/` | D1 schema |
| `scripts/make_fixtures.py` | Generates `.eml` test messages |
| `SECURITY.md` | Threat model and limits |

## Develop
```bash
rustup target add wasm32-unknown-unknown && cargo install worker-build
cargo test -p emailsnap-core                 # core logic tests
(cd web && npm ci && npm test && npm run build)
printf 'CODE_HMAC_KEY=%s\n' "$(openssl rand -hex 32)" > .dev.vars
wrangler d1 migrations apply DB --local
wrangler dev                   # worker + built web app on :8787
```
Send a fixture through the email handler (Workers AI calls are real and billed):
```bash
python3 scripts/make_fixtures.py /tmp/fx tester@example.com review@emailsnap.app
sqlite-style seed: wrangler d1 execute DB --local --command \
  "INSERT INTO users VALUES('u1',1); INSERT INTO settings VALUES('u1','name_surname_dd-mm-yyyy',1,1); INSERT INTO senders VALUES('tester@example.com','u1',1);"
curl -X POST "localhost:8787/cdn-cgi/handler/email?from=tester@example.com&to=review@emailsnap.app" --data-binary @/tmp/fx/clean.eml
```
Replies are written under `.wrangler/tmp/email/`.

## Deploy (single environment)
1. `emailsnap.app` on Cloudflare with no conflicting DNS records (old SES MX/SPF/DKIM and any apex A/CNAME must be removed first).
2. `wrangler email sending enable emailsnap.app` and `wrangler email routing enable emailsnap.app`.
3. `wrangler d1 create emailsnap` (id already in `wrangler.toml`), `wrangler d1 migrations apply DB --remote`.
4. `openssl rand -hex 32 | wrangler secret put CODE_HMAC_KEY`
5. `(cd web && npm run build) && wrangler deploy` (serves the app on `emailsnap.app`).
6. Routing rule: `review@emailsnap.app` -> Worker `emailsnap` (`wrangler email routing rules create emailsnap.app`).
7. Firebase console -> Authentication -> Settings -> Authorized domains: add `emailsnap.app`.
