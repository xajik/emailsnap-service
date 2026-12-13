import { Link, useLocation } from "react-router-dom";
import "./landing.css";

const sections = [
  { id: "overview", label: "Overview", icon: "✉" },
  { id: "how", label: "How it works", icon: "↪" },
  { id: "examples", label: "Use cases", icon: "▤" },
];

const inboxExamples = [
  {
    title: "Clinic intake",
    situation: "A clinic gets referrals from several practices, each with its own naming habits.",
    incoming: "scan_0198.pdf",
    renamed: "referral_PT-1042.pdf",
    summary: "Referral ID PT-1042 · Physical therapy · Dated 12 March",
  },
  {
    title: "Sales leads for a CRM",
    situation: "Lead forms from events and partners land in one inbox. Copy the key details from the reply into your CRM.",
    incoming: "attachment_1.pdf",
    renamed: "Northline_demo-request.pdf",
    summary: "Company: Northline · Action: schedule a product demo by 19 March",
  },
];

function InvoiceExample() {
  return (
    <figure className="lp-example">
      <figcaption>
        <span><span aria-hidden="true">✉</span> Inbox example</span>
        <strong>scan from copier</strong>
      </figcaption>
      <div className="lp-example-message">
        <div className="lp-email-meta">
          <strong>Northline Billing</strong>
          <span>to you</span>
        </div>
        <p>Hi, see attached. Thanks.</p>
        <div className="lp-email-attachment">
          <span aria-hidden="true">PDF</span>
          <strong>scan_0043.pdf</strong>
        </div>
      </div>
      <div className="lp-example-forward">
        <span aria-hidden="true">↪</span>
        <span>You forward the email to <strong>review@emailsnap.app</strong></span>
      </div>
      <div className="lp-example-message lp-example-reply">
        <div className="lp-email-meta">
          <strong>EmailSnap</strong>
          <span>replied to you</span>
        </div>
        <div className="lp-email-attachment">
          <span aria-hidden="true">PDF</span>
          <strong>Northline_INV-1042.pdf</strong>
        </div>
        <div className="lp-email-summary">
          <h3>AI summary</h3>
          <p>Northline sent invoice INV-1042 for $480.</p>
          <ul>
            <li><strong>Action item:</strong> Pay the invoice</li>
            <li><strong>Deadline:</strong> 26 March</li>
          </ul>
        </div>
      </div>
    </figure>
  );
}

export default function Landing({ user }) {
  const { hash } = useLocation();
  const currentSection = sections.find(({ id }) => hash === `#${id}`)?.id ?? "overview";

  return (
    <div className="lp">
      <div className="lp-wrap lp-workspace">
        <nav className="lp-folders" aria-label="Homepage sections">
          {sections.map(({ id, label, icon }) => (
            <a key={id} href={`#${id}`} aria-current={id === currentSection ? "location" : undefined}>
              <span aria-hidden="true">{icon}</span>{label}
            </a>
          ))}
        </nav>

        <div className="lp-reading-pane">
          <section className="lp-hero" id="overview">
            <div>
              <h1>Stop renaming files by hand.</h1>
              <p className="lp-lead">
                Forward an email with a readable document. EmailSnap replies with a clearly named file
                and an optional AI summary.
              </p>
              <div className="lp-actions">
                <Link className="lp-button" to={user ? "/app" : "/login"}>
                  {user ? "Open dashboard" : "Start free"}
                </Link>
                <a className="lp-how-link" href="#how">How it works <span aria-hidden="true">↓</span></a>
              </div>
              <p className="lp-fine">10 free emails per month · No credit card</p>
            </div>
            <InvoiceExample />
          </section>

          <section className="lp-workflow" id="how">
            <h2>How to use EmailSnap</h2>
            <ol className="lp-steps" role="list">
              <li>
                <span aria-hidden="true">1</span>
                <div>
                  <h3>Receive a poorly named attachment</h3>
                  <p>An invoice, receipt or form lands in your inbox with a filename like <strong>scan_0043.pdf</strong>.</p>
                </div>
              </li>
              <li>
                <span aria-hidden="true">2</span>
                <div>
                  <h3>Forward it to EmailSnap</h3>
                  <p>Keep the attachment on the email and forward it from your verified address to <strong>review@emailsnap.app</strong>.</p>
                </div>
              </li>
              <li>
                <span aria-hidden="true">3</span>
                <div>
                  <h3>Get back an organized file</h3>
                  <p>Get the renamed attachment and, if enabled, an AI summary that highlights key details, action items and deadlines when they’re stated.</p>
                </div>
              </li>
            </ol>
            <p className="lp-fine lp-workflow-note">
              Verify your sending address once and customize your filename pattern in the dashboard.
              Supported formats are PDF, PNG, JPEG, WebP and TIFF.
            </p>
          </section>

          <section className="lp-use-cases" id="examples">
            <h2>Examples from busy inboxes</h2>
            <div className="lp-use-case-grid">
              {inboxExamples.map(({ title, situation, incoming, renamed, summary }) => (
                <article className="lp-use-case" key={title}>
                  <h3>{title}</h3>
                  <p>{situation}</p>
                  <div className="lp-file-change">
                    <code>{incoming}</code>
                    <span role="img" aria-label="renamed to">→</span>
                    <code>{renamed}</code>
                  </div>
                  <p><strong>Optional AI summary:</strong> {summary}</p>
                </article>
              ))}
            </div>
          </section>
        </div>
      </div>
    </div>
  );
}
