import { useEffect } from "react";
import { Link } from "react-router-dom";
import "./landing.css";

const ICONS = {
  mail: "M20 4H4a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V6a2 2 0 0 0-2-2Zm0 4-8 5-8-5V6l8 5 8-5v2Z",
  forward: "m12 8 0-4 8 8-8 8 0-4.1c-5 0-8.5 1.6-11 5.1 1-5 4-10 11-13Z",
  reply: "M10 9V5l-7 7 7 7v-4.1c5 0 8.5 1.6 11 5.1-1-5-4-10-11-12Z",
  spark: "M12 2c.6 5.4 4.6 9.4 10 10-5.4.6-9.4 4.6-10 10-.6-5.4-4.6-9.4-10-10 5.4-.6 9.4-4.6 10-10Z",
  shield: "M12 2 4 5v6c0 5 3.4 9.7 8 11 4.6-1.3 8-6 8-11V5l-8-3Zm-1 14-4-4 1.4-1.4L11 13.2l5.6-5.6L18 9l-7 7Z",
  lock: "M18 8h-1V6a5 5 0 0 0-10 0v2H6a2 2 0 0 0-2 2v10a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V10a2 2 0 0 0-2-2ZM9 6a3 3 0 0 1 6 0v2H9V6Z",
  file: "M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8l-6-6Zm-1 7V3.5L18.5 9H13Z",
  check: "m9 16.2-3.5-3.5L4 14.1l5 5 11-11-1.4-1.4L9 16.2Z",
  user: "M12 12a5 5 0 1 0 0-10 5 5 0 0 0 0 10Zm0 2c-3.3 0-10 1.7-10 5v3h20v-3c0-3.3-6.7-5-10-5Z",
};

function Icon({ name, size = 20 }) {
  return (
    <svg className="lp-icon" viewBox="0 0 24 24" width={size} height={size} aria-hidden="true">
      <path d={ICONS[name]} fill="currentColor" />
    </svg>
  );
}

const trust = [
  { big: "10 / month", small: "emails free, no card" },
  { big: "0 stored", small: "processed in memory only" },
  { big: "5 formats", small: "PDF, PNG, JPEG, WebP, TIFF" },
  { big: "Open-source AI", small: "no black-box vendor" },
];

const messy = ["scan_0043.pdf", "IMG_2291.jpg", "attachment_1.pdf", "Document (3).pdf"];
const tidy = [
  { name: "Northline_INV-1042_26-03-2026.pdf", note: "Invoice for $480, pay by 26 March" },
  { name: "Maria_Lopez_knee-MRI_14-02-2026.jpg", note: "MRI report, follow-up in 2 weeks" },
  { name: "Acme_demo-request_19-03-2026.pdf", note: "Lead wants a product demo" },
  { name: "Lease_Oak-St_01-05-2026.pdf", note: "Lease renewal, sign by 1 May" },
];

const steps = [
  { icon: "user", title: "Verify your address once", text: "Sign in, add the address you forward from, and set a filename pattern such as name_surname_medical_condition_dd-mm-yyyy." },
  { icon: "forward", title: "Forward the email", text: "Send any message with a PDF or image to review@emailsnap.app. Photos and scans work too." },
  { icon: "reply", title: "Get it back, organized", text: "Within moments you receive the same file with a clean name, plus an optional AI summary with actions and deadlines." },
];

const useCases = [
  { title: "Clinics", text: "Referrals from many practices, each named differently.", from: "scan_0198.pdf", to: "referral_PT-1042.pdf" },
  { title: "Sales and CRM", text: "Event and partner leads land in one inbox. Copy the key facts into your CRM.", from: "attachment_1.pdf", to: "Northline_demo-request.pdf" },
  { title: "Finance and admin", text: "Invoices and receipts, filed with the amount and the due date.", from: "Document (3).pdf", to: "Northline_INV-1042.pdf" },
];

function Attachment({ name, size, fresh }) {
  return (
    <div className={`lp-attachment${fresh ? " is-new" : ""}`}>
      <span className="lp-pdf" aria-hidden="true">PDF</span>
      <span className="lp-attachment-text">
        <strong>{name}</strong>
        <small>{size}</small>
      </span>
    </div>
  );
}

function Message({ kind, step, tag, icon, avatar, sender, to, children }) {
  return (
    <li className={`lp-message lp-${kind}`}>
      <span className="lp-step-no" aria-hidden="true">{step}</span>
      <div className="lp-avatar" aria-hidden="true">{avatar}</div>
      <div className="lp-message-main">
        <div className="lp-message-head">
          <p><strong>{sender}</strong> <span>to {to}</span></p>
          <span className="lp-tag"><Icon name={icon} size={14} />{tag}</span>
        </div>
        <div className="lp-body">{children}</div>
      </div>
    </li>
  );
}

function Demo() {
  return (
    <div className="lp-demo" aria-label="Example: an email with a badly named PDF is forwarded and returned renamed with an AI summary">
      <div className="lp-demo-top">
        <span className="lp-dot" /><span className="lp-dot" /><span className="lp-dot" />
        <p>Invoice from Northline</p>
      </div>
      <ol className="lp-thread">
        <Message kind="received" step="1" tag="Received" icon="mail" avatar="N" sender="Northline Billing" to="me">
          <p>Hi, see attached. Thanks.</p>
          <Attachment name="scan_0043.pdf" size="84 KB" />
        </Message>
        <Message kind="forward" step="2" tag="You forward it" icon="forward" avatar="Y" sender="You" to={<strong className="lp-addr">review@emailsnap.app</strong>}>
          <Attachment name="scan_0043.pdf" size="84 KB" />
        </Message>
        <Message kind="reply" step="3" tag="EmailSnap replies" icon="reply" avatar="E" sender="EmailSnap" to="me">
          <Attachment name="Northline_INV-1042_26-03-2026.pdf" size="84 KB" fresh />
          <div className="lp-summary">
            <h3><Icon name="spark" size={14} /> AI summary</h3>
            <p>Northline invoice INV-1042 for $480.</p>
            <dl>
              <div><dt>Action</dt><dd>Pay the invoice</dd></div>
              <div><dt>Deadline</dt><dd>26 March</dd></div>
            </dl>
          </div>
        </Message>
      </ol>
    </div>
  );
}

export default function Landing({ user }) {
  const cta = user ? "/app" : "/login";
  const ctaLabel = user ? "Open dashboard" : "Start free";

  useEffect(() => {
    if (window.location.hash) document.getElementById(window.location.hash.slice(1))?.scrollIntoView();
  }, []);

  return (
    <div className="lp">
      <section className="lp-hero">
        <div className="lp-wrap lp-hero-grid">
          <div className="lp-hero-copy">
            <p className="lp-eyebrow"><Icon name="spark" size={14} /> AI for your inbox attachments</p>
            <h1>Forward a messy attachment. Get it back <em>named and summarized.</em></h1>
            <p className="lp-sub">
              EmailSnap reads your PDFs and scans with AI, renames them with your own pattern,
              and replies with a short summary. Nothing is stored.
            </p>
            <div className="lp-cta-row">
              <Link className="lp-button" to={cta}>{ctaLabel}</Link>
              <a className="lp-ghost" href="#how">See how it works</a>
            </div>
            <p className="lp-fine">10 emails a month free. No credit card.</p>
            <div className="lp-rename-strip" aria-label="Filename before and after">
              <code>scan_0043.pdf</code>
              <span aria-label="becomes">→</span>
              <code className="lp-new">Northline_INV-1042_26-03-2026.pdf</code>
            </div>
          </div>
          <Demo />
        </div>
      </section>

      <section className="lp-trust" aria-label="Key facts">
        <ul className="lp-wrap">
          {trust.map(({ big, small }) => (
            <li key={big}><strong>{big}</strong><span>{small}</span></li>
          ))}
        </ul>
      </section>

      <section className="lp-section" id="problem" aria-labelledby="problem-title">
        <div className="lp-wrap">
          <h2 id="problem-title">Your inbox is full of files you have to open to understand</h2>
          <p className="lp-section-sub">People lose time and files because attachments arrive named by scanners and phones. EmailSnap turns each one into something you can find and act on.</p>
          <div className="lp-compare">
            <div className="lp-before">
              <h3>Today</h3>
              <ul>{messy.map((n) => <li key={n}><Icon name="file" size={18} /><code>{n}</code></li>)}</ul>
              <p>Open each file to learn what it is, then rename it by hand.</p>
            </div>
            <div className="lp-after">
              <h3>With EmailSnap</h3>
              <ul>
                {tidy.map(({ name, note }) => (
                  <li key={name}><Icon name="check" size={18} /><div><code>{name}</code><span>{note}</span></div></li>
                ))}
              </ul>
            </div>
          </div>
        </div>
      </section>

      <section className="lp-section lp-tint" id="how" aria-labelledby="how-title">
        <div className="lp-wrap">
          <h2 id="how-title">How it works</h2>
          <ol className="lp-steps">
            {steps.map(({ icon, title, text }, i) => (
              <li key={title}>
                <span className="lp-step-icon"><Icon name={icon} size={24} /></span>
                <span className="lp-step-num">Step {i + 1}</span>
                <h3>{title}</h3>
                <p>{text}</p>
              </li>
            ))}
          </ol>
        </div>
      </section>

      <section className="lp-section lp-tint" id="usecases" aria-labelledby="use-title">
        <div className="lp-wrap">
          <h2 id="use-title">Made for people who live in their inbox</h2>
          <div className="lp-cards lp-cards-3">
            {useCases.map(({ title, text, from, to }) => (
              <article className="lp-card" key={title}>
                <h3>{title}</h3>
                <p>{text}</p>
                <div className="lp-rename">
                  <code>{from}</code>
                  <span aria-label="becomes">→</span>
                  <code className="lp-new">{to}</code>
                </div>
              </article>
            ))}
          </div>
        </div>
      </section>

      <section className="lp-final">
        <div className="lp-wrap">
          <h2>Never open scan_0043.pdf again.</h2>
          <p>Ten emails a month on the house. Set up takes two minutes.</p>
          <Link className="lp-button lp-button-light" to={cta}>{ctaLabel}</Link>
        </div>
      </section>
    </div>
  );
}
