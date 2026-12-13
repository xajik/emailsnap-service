//! EmailSnap Cloudflare Worker: inbound email processing + authenticated settings API.
//! No email content is ever persisted; see SECURITY.md.

mod ai;
mod api;
mod db;
mod mailer;
mod pipeline;
mod util;

use worker::*;

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    console_error_panic_hook_init();
    api::handle(req, env).await
}

#[event(email)]
async fn email(message: ForwardableEmailMessage, env: Env, _ctx: Context) -> Result<()> {
    console_error_panic_hook_init();
    pipeline::handle(message, env).await
}

fn console_error_panic_hook_init() {
    // `worker` installs its own panic hook; kept as a seam for extra metadata-only logging.
}
