import { Link } from "react-router-dom";
import "./landing.css";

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
            Forward a PDF or photo. EmailSnap reads it and sends it back with a filename
            based on what’s inside and an optional summary.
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
              <h3>Set up your account</h3>
              <p>Verify your email and choose what goes in the filename, such as vendor and date.</p>
            </div>
          </li>
          <li>
            <span aria-hidden="true">2</span>
            <div>
              <h3>Send a document</h3>
              <p>From your verified address, email a PDF or photo to <strong>review@emailsnap.app</strong>.</p>
            </div>
          </li>
          <li>
            <span aria-hidden="true">3</span>
            <div>
              <h3>Save the renamed file</h3>
              <p>Download the attachment from EmailSnap’s reply. Try it with an invoice, receipt or form.</p>
            </div>
          </li>
        </ol>
      </section>
    </div>
  );
}
