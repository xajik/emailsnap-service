import { Link, useLocation } from "react-router-dom";
import "./landing.css";

const sections = [
  { id: "thread", label: "Thread", icon: "✉" },
  { id: "how", label: "How it works", icon: "↪" },
  { id: "examples", label: "Use cases", icon: "▤" },
  { id: "pricing", label: "Pricing", icon: "$" },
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

function Attachment({ name }) {
  return (
    <div className="lp-attachment">
      <span aria-hidden="true">PDF</span>
      <strong>{name}</strong>
    </div>
  );
}

function ThreadMessage({ sender, recipient, label, children }) {
  return (
    <li className="lp-message">
      <div className="lp-message-header">
        <span className="lp-message-avatar" aria-hidden="true">{sender[0]}</span>
        <div className="lp-message-address">
          <h2>{sender}</h2>
          <p>to {recipient}</p>
        </div>
        <span className="lp-message-label">{label}</span>
      </div>
      <div className="lp-message-content">{children}</div>
    </li>
  );
}

function InvoiceExample() {
  return (
    <ol className="lp-thread" aria-label="Three messages in the example thread" role="list">
      <ThreadMessage sender="Northline Billing" recipient="you" label="Received">
        <p>Hi, see attached. Thanks.</p>
        <Attachment name="scan_0043.pdf" />
      </ThreadMessage>
      <ThreadMessage sender="You" recipient="review@emailsnap.app" label="Forwarded">
        <p>Fwd: scan from copier</p>
        <Attachment name="scan_0043.pdf" />
      </ThreadMessage>
      <ThreadMessage sender="EmailSnap" recipient="you" label="Reply">
        <Attachment name="Northline_INV-1042.pdf" />
        <div className="lp-email-summary">
          <h3>AI summary</h3>
          <p>Northline sent invoice INV-1042 for $480.</p>
          <ul>
            <li><strong>Action item:</strong> Pay the invoice</li>
            <li><strong>Deadline:</strong> 26 March</li>
          </ul>
        </div>
      </ThreadMessage>
    </ol>
  );
}

function StartLink({ user }) {
  return (
    <Link className="lp-button" to={user ? "/app" : "/login"}>
      {user ? "Open dashboard" : "Start free"}
    </Link>
  );
}

export default function Landing({ user }) {
  const { hash } = useLocation();
  const currentSection = sections.find(({ id }) => hash === `#${id}`)?.id ?? "thread";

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
          <section className="lp-thread-section" id="thread" aria-labelledby="thread-title">
            <div className="lp-thread-header">
              <div>
                <p className="lp-thread-caption">Example email thread</p>
                <h1 id="thread-title">scan from copier</h1>
                <p className="lp-thread-description">Forward a document. Get back a clear filename and an optional AI summary.</p>
              </div>
              <StartLink user={user} />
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
            <p className="lp-workflow-note">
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

          <section className="lp-pricing" id="pricing" aria-labelledby="pricing-title">
            <h2 id="pricing-title">Pricing</h2>
            <div className="lp-pricing-plan">
              <div>
                <h3>Free</h3>
                <p>10 emails per month with custom filenames and optional AI summaries. No credit card required.</p>
              </div>
              <StartLink user={user} />
            </div>
          </section>
        </div>
      </div>
    </div>
  );
}
