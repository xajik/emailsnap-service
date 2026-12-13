import { Link } from "react-router-dom";
import "./landing.css";

const steps = [
  {
    title: "Choose a naming pattern",
    description: "Verify your email address, then choose which fields should appear in the filename, such as vendor, invoice number and date.",
  },
  {
    title: "Forward a PDF or photo",
    description: "Send the attachment to review@emailsnap.app from your verified address, using the email app you already have.",
  },
  {
    title: "Get a file ready to save",
    description: "EmailSnap reads the document and replies with the renamed attachment and, if you turn it on, a short summary.",
  },
];

const useCases = [
  {
    title: "Finance & bookkeeping",
    description: "Give invoices and receipts consistent names before saving them to client folders.",
    example: "vendor_reference_dd-mm-yyyy",
  },
  {
    title: "Operations & admin",
    description: "Make purchase orders and delivery notes easier to find by supplier, reference and date.",
    example: "supplier_order_dd-mm-yyyy",
  },
  {
    title: "Client services",
    description: "Organize incoming forms and agreements by client, document type and date.",
    example: "client_document_dd-mm-yyyy",
  },
];

function StartLink({ user, children }) {
  return (
    <Link className="lp-button" to={user ? "/app" : "/login"}>
      {user ? "Open dashboard" : children} <span aria-hidden="true">↗</span>
    </Link>
  );
}

function InvoiceExample() {
  return (
    <figure className="lp-example">
      <figcaption>
        <span><span className="lp-example-dot" aria-hidden="true" /> The inbox workflow</span>
        <span className="lp-example-label">Invoice example</span>
      </figcaption>

      <div className="lp-message">
        <div className="lp-message-heading">
          <span className="lp-message-icon" aria-hidden="true">↑</span>
          <div>
            <strong>Forward an attachment</strong>
            <div>To review@emailsnap.app</div>
          </div>
        </div>
        <div className="lp-attachment">
          <span aria-hidden="true">PDF</span>
          <strong>scan_0043.pdf</strong>
        </div>
      </div>

      <div className="lp-example-connector">
        <span><span aria-hidden="true">↓</span> Read and renamed by EmailSnap</span>
      </div>

      <div className="lp-message lp-message-reply">
        <div className="lp-message-heading">
          <span className="lp-message-icon" aria-hidden="true">↳</span>
          <div>
            <strong>Reply from EmailSnap</strong>
            <div>Renamed attachment and summary</div>
          </div>
        </div>
        <div className="lp-attachment">
          <span aria-hidden="true">PDF</span>
          <strong>Northline_INV-1042_12-03-2026.pdf</strong>
        </div>
        <p>Northline invoice INV-1042 for $480, dated 12 March 2026.</p>
      </div>
    </figure>
  );
}

export default function Landing({ user }) {
  return (
    <div className="lp">
      <section className="lp-hero">
        <div className="lp-wrap lp-hero-grid">
          <div>
            <p className="lp-kicker">Document automation by email</p>
            <h1>Forward a file.<br /><em>Get it back organized.</em></h1>
            <p className="lp-lead">
              Email a PDF or photo to EmailSnap. AI reads the attachment and sends it back with the filename you want
              and an optional summary, right in your inbox.
            </p>
            <div className="lp-actions">
              <StartLink user={user}>Start for free</StartLink>
              <a className="lp-button lp-button-secondary" href="#how">See how it works <span aria-hidden="true">↓</span></a>
            </div>
            <p className="lp-fine">10 free emails per month · No credit card required</p>
          </div>
          <InvoiceExample />
        </div>
      </section>

      <div className="lp-wrap">
        <ul className="lp-highlights" role="list">
          <li><strong>Email in, email out</strong><span>Works in the inbox you already use</span></li>
          <li><strong>Your naming rules</strong><span>Choose the fields and date format</span></li>
          <li><strong>In-memory processing</strong><span>EmailSnap keeps no copy of your documents</span></li>
        </ul>
      </div>

      <section className="lp-section" id="how">
        <div className="lp-wrap">
          <div className="lp-section-heading">
            <p className="lp-kicker">How it works</p>
            <h2>From unnamed scan to ready-to-file.</h2>
          </div>
          <ol className="lp-grid lp-steps" role="list">
            {steps.map(({ title, description }, index) => (
              <li key={title}>
                <span className="lp-step-number" aria-hidden="true">{index + 1}</span>
                <h3>{title}</h3>
                <p>{description}</p>
              </li>
            ))}
          </ol>
        </div>
      </section>

      <section className="lp-section lp-use-cases" id="use-cases">
        <div className="lp-wrap">
          <div className="lp-section-heading">
            <p className="lp-kicker">Where it fits</p>
            <h2>Built for work that starts in the inbox.</h2>
            <p>Invoices, purchase orders and client forms already arrive by email. EmailSnap automates the naming step before those files move into the folders and systems teams already use.</p>
          </div>
          <div className="lp-grid lp-cases">
            {useCases.map(({ title, description, example }) => (
              <article key={title}>
                <h3>{title}</h3>
                <p>{description}</p>
                <code>{example}</code>
              </article>
            ))}
          </div>
        </div>
      </section>

      <section className="lp-section lp-privacy" id="privacy">
        <div className="lp-wrap lp-split">
          <div className="lp-section-heading">
            <p className="lp-kicker">Privacy by design</p>
            <h2>Documents stay in your workflow.</h2>
            <p>Processing runs on Cloudflare Workers. EmailSnap discards the attachments, extracted text and summary after sending your reply.</p>
            <Link className="lp-text-link" to="/privacy">Read the privacy policy <span aria-hidden="true">↗</span></Link>
          </div>
          <dl className="lp-privacy-details">
            <div><dt>Sender verification</dt><dd>EmailSnap processes mail from verified addresses and sends the reply back to the sender.</dd></div>
            <div><dt>Document handling</dt><dd>Attachments are checked before AI processing. Document content is handled in memory.</dd></div>
            <div><dt>Account data</dt><dd>Your settings, verified addresses and usage counters support the service.</dd></div>
          </dl>
        </div>
      </section>

      <section className="lp-section" id="pricing">
        <div className="lp-wrap">
          <div className="lp-section-heading lp-roadmap-heading">
            <p className="lp-kicker">Pricing &amp; roadmap</p>
            <h2>From personal filing to team workflows.</h2>
            <p>Free gives individuals a way to try the workflow on real documents. The paid roadmap builds on the same intake channel with higher volume for professionals and shared rules for teams.</p>
          </div>
          <div className="lp-grid lp-plans">
            <article className="lp-plan lp-plan-live">
              <p className="lp-plan-status">Available now</p>
              <h3>Free</h3>
              <p className="lp-plan-price">$0 <span>/ month</span></p>
              <p>10 emails per month, a custom filename pattern and optional summaries.</p>
              <StartLink user={user}>Get started</StartLink>
            </article>
            <article className="lp-plan">
              <p className="lp-plan-status">Planned</p>
              <h3>Pro</h3>
              <p>Higher volume and multiple naming rules for professionals who process documents every day.</p>
            </article>
            <article className="lp-plan">
              <p className="lp-plan-status">Planned</p>
              <h3>Teams</h3>
              <p>Shared intake, client-specific rules and integrations for firms with recurring document workflows.</p>
            </article>
          </div>
        </div>
      </section>

      <section className="lp-final">
        <div className="lp-wrap lp-split">
          <div>
            <h2>Try it with an attachment from your inbox.</h2>
            <p>Choose a naming pattern, forward a file and see what comes back.</p>
          </div>
          <StartLink user={user}>Start for free</StartLink>
        </div>
      </section>
    </div>
  );
}
