import { Link } from "react-router-dom";
import "./landing.css";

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
    summary: "Company: Northline · Request: product demo · Follow-up: next week",
  },
];

function InvoiceExample() {
  return (
    <figure className="lp-example">
      <figcaption>Example <span>·</span> An invoice</figcaption>
      <div className="lp-example-row">
        <div className="lp-example-label">You send</div>
        <strong className="lp-file">scan_0043.pdf</strong>
      </div>
      <div className="lp-example-row lp-example-reply">
        <div className="lp-example-label">EmailSnap sends back</div>
        <strong className="lp-file">Northline_INV-1042.pdf</strong>
        <p>Optional summary: Northline invoice for $480.</p>
      </div>
    </figure>
  );
}

export default function Landing({ user }) {
  return (
    <div className="lp">
      <section className="lp-wrap lp-hero">
        <div>
          <h1>Stop renaming files by hand.</h1>
          <p className="lp-lead">
            Forward an email with a readable document. EmailSnap replies with a clearly named file
            and an optional summary of the key details.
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

      <section className="lp-wrap lp-workflow" id="how">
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
              <p>The reply includes a filename built from details such as the vendor and invoice number. Turn on summaries to see key details like the invoice amount in the email.</p>
            </div>
          </li>
        </ol>
        <p className="lp-fine lp-workflow-note">
          Verify your sending address once and customize your filename pattern in the dashboard.
          Supported formats are PDF, PNG, JPEG, WebP and TIFF.
        </p>
      </section>

      <section className="lp-wrap lp-use-cases">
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
              <p><strong>Optional summary:</strong> {summary}</p>
            </article>
          ))}
        </div>
      </section>
    </div>
  );
}
