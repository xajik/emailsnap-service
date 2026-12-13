import { Link } from "react-router-dom";

const CTA = ({ user, children }) => (
  <Link className="btn btn-lg" to={user ? "/app" : "/login"}>
    {user ? "Open dashboard" : children}
  </Link>
);

export default function Landing({ user }) {
  return (
    <div className="lp">
      {/* HERO */}
      <section className="lp-hero">
        <div className="lp-wrap hero-grid">
          <div>
            <span className="pill">AI document filing · privacy by design</span>
            <h1>
              Your documents, <span className="grad">named and summarized</span> by AI. Straight from your inbox.
            </h1>
            <p className="lead">
              Email a scan or a PDF. EmailSnap reads it with AI, renames it with <b>your own pattern</b> and replies in seconds
              with the file and a short summary. No app, no folders, no storage.
            </p>
            <div className="cta-row">
              <CTA user={user}>Start free</CTA>
              <a className="btn btn-ghost btn-lg" href="#how">See how it works</a>
            </div>
            <p className="fine">Free plan: <b>10 emails every month</b>. No credit card.</p>
          </div>

          <div className="demo" aria-label="Example of an email being renamed">
            <div className="mail">
              <div className="mail-head"><b>To:</b> review@emailsnap.app</div>
              <div className="file bad"><span className="ico">PDF</span> scan_0043_final(2).pdf</div>
            </div>
            <div className="arrow" aria-hidden="true"><span className="spark">✦ AI reads · extracts · renames</span></div>
            <div className="mail reply">
              <div className="mail-head"><b>Re:</b> your documents</div>
              <div className="file good"><span className="ico ok">PDF</span> John_Smith_diabetes_12-03-2025.pdf</div>
              <p className="sum">Summary: Type 2 diabetes follow-up on 12 March 2025, HbA1c 7.2%.</p>
              <div className="pattern">pattern: <code>name_surname_medical_condition_dd-mm-yyyy</code></div>
            </div>
          </div>
        </div>
      </section>

      {/* PROBLEM */}
      <section className="lp-sec">
        <div className="lp-wrap">
          <span className="eyebrow">The problem</span>
          <h2>Documents pile up. Nobody has time to file them.</h2>
          <div className="cols3">
            <div className="tile"><div className="big">📂</div><h3>Chaos in the folder</h3><p>Scans arrive as <code>IMG_4021.pdf</code> and <code>scan(3).pdf</code>. Finding last year's lab result means opening files one by one.</p></div>
            <div className="tile"><div className="big">⏱️</div><h3>Manual, repetitive work</h3><p>Clinics, accountants, agencies and families rename and summarize the same kinds of documents by hand, every day.</p></div>
            <div className="tile"><div className="big">🔓</div><h3>Privacy trade-off</h3><p>Existing tools want you to upload sensitive files into yet another cloud that keeps them forever.</p></div>
          </div>
        </div>
      </section>

      {/* SOLUTION */}
      <section className="lp-sec alt" id="how">
        <div className="lp-wrap">
          <span className="eyebrow">The solution</span>
          <h2>The fastest way to file a document is to email it.</h2>
          <div className="steps3">
            <div className="step"><span className="num">1</span><h3>Set your pattern</h3><p>Write any pattern, such as <code>name_surname_medical_condition_dd-mm-yyyy</code>. Free form, in your words.</p></div>
            <div className="step"><span className="num">2</span><h3>Email the document</h3><p>Forward a PDF or photo from a verified address to <b>review@emailsnap.app</b>. Works from any phone or mail client.</p></div>
            <div className="step"><span className="num">3</span><h3>Get it back, filed</h3><p>Seconds later you receive the renamed file and, if you tick the box, a plain-language summary.</p></div>
          </div>
        </div>
      </section>

      {/* AI */}
      <section className="lp-sec dark">
        <div className="lp-wrap">
          <span className="eyebrow light">The AI behind it</span>
          <h2>Built AI-first, on open models, at the edge.</h2>
          <p className="sub">Every document passes through a pipeline designed so the AI helps you without ever being able to hurt you.</p>
          <div className="pipe">
            {[
              ["Verify", "DMARC-authenticated sender, matched to your account"],
              ["Inspect", "Allowlisted file types, active-content and bomb checks"],
              ["Read", "PDF text layer + vision-model OCR for scans and photos"],
              ["Screen", "Prompt-injection heuristics and an AI classifier"],
              ["Understand", "LLM extracts the fields your pattern asks for"],
              ["Reply", "Sanitized filename + summary, sent only to you"],
            ].map(([t, d], i) => (
              <div className="node" key={t}><span className="idx">{i + 1}</span><b>{t}</b><span>{d}</span></div>
            ))}
          </div>
          <div className="cols3 ai">
            <div className="tile d"><h3>Vision + language models</h3><p>Open-weight vision and LLM models on Cloudflare Workers AI read scans, understand context, and fill your pattern. No data leaves Cloudflare's network.</p></div>
            <div className="tile d"><h3>Prompt-injection resistant</h3><p>Documents are untrusted data. The model has no tools or network, answers in strict JSON, and its output can never choose a recipient or a header.</p></div>
            <div className="tile d"><h3>Rust, end to end</h3><p>The engine is written in Rust and compiled to WebAssembly: small, memory-safe and fast at global edge locations.</p></div>
          </div>
        </div>
      </section>

      {/* PRIVACY */}
      <section className="lp-sec">
        <div className="lp-wrap two">
          <div>
            <span className="eyebrow">Privacy by architecture</span>
            <h2>We can't leak what we never keep.</h2>
            <p className="sub">Most document tools store your files and promise to protect them. EmailSnap is built so there is nothing to protect.</p>
            <ul className="ticks">
              <li><b>In-memory only.</b> Email, attachments, extracted text and summary exist for a single request, then they are gone.</li>
              <li><b>Metadata only in the database.</b> Your settings and verified addresses. Never content.</li>
              <li><b>Only you.</b> We process mail from addresses you verified and reply only to them.</li>
              <li><b>Delete anytime.</b> One click removes your account data.</li>
            </ul>
          </div>
          <div className="vault" aria-hidden="true">
            <div className="row"><span>Email body</span><i>not stored</i></div>
            <div className="row"><span>Attachments</span><i>not stored</i></div>
            <div className="row"><span>OCR text</span><i>not stored</i></div>
            <div className="row"><span>Summary</span><i>not stored</i></div>
            <div className="row keep"><span>Your settings</span><i className="keep">stored</i></div>
          </div>
        </div>
      </section>

      {/* USE CASES */}
      <section className="lp-sec alt">
        <div className="lp-wrap">
          <span className="eyebrow">Who it's for</span>
          <h2>Anyone who files documents for a living, or for a family.</h2>
          <div className="cols4">
            {[
              ["🏥", "Clinics & patients", "Lab results and referrals named by patient, condition and date."],
              ["🧾", "Accountants", "Invoices and receipts filed by vendor, amount and period."],
              ["⚖️", "Legal & HR", "Contracts and forms sorted by party, type and date."],
              ["🏠", "Families", "School, insurance and tax papers, findable in seconds."],
            ].map(([i, t, d]) => (
              <div className="tile" key={t}><div className="big">{i}</div><h3>{t}</h3><p>{d}</p></div>
            ))}
          </div>
        </div>
      </section>

      {/* PRICING */}
      <section className="lp-sec" id="pricing">
        <div className="lp-wrap">
          <span className="eyebrow">Pricing</span>
          <h2>Start free. Grow when your inbox does.</h2>
          <div className="plans">
            <div className="plan featured">
              <span className="badge">Available now</span>
              <h3>Free</h3>
              <div className="price">$0<small> / month</small></div>
              <ul><li><b>10 emails per month</b></li><li>Your own file name pattern</li><li>Optional AI summary</li><li>Verified sender addresses</li><li>Zero data retention</li></ul>
              <CTA user={user}>Get started free</CTA>
            </div>
            <div className="plan soon">
              <span className="badge muted-badge">Coming soon</span>
              <h3>Pro</h3>
              <div className="price">Higher volume</div>
              <ul><li>More emails per month</li><li>Priority processing</li><li>Multiple patterns &amp; rules</li><li>Larger attachments</li></ul>
            </div>
            <div className="plan soon">
              <span className="badge muted-badge">Planned</span>
              <h3>Teams</h3>
              <div className="price">For practices &amp; firms</div>
              <ul><li>Shared team inbox</li><li>Custom rules per client</li><li>Audit-friendly by design</li><li>Integrations</li></ul>
            </div>
          </div>
        </div>
      </section>

      {/* VISION */}
      <section className="lp-sec alt">
        <div className="lp-wrap two">
          <div>
            <span className="eyebrow">Why now</span>
            <h2>Email is still where documents live. AI finally makes it useful.</h2>
          </div>
          <div>
            <ul className="ticks">
              <li><b>Zero-friction distribution.</b> Email needs no install and no behaviour change. Every user already has the client.</li>
              <li><b>Edge AI economics.</b> Open models on a global edge network keep cost per document low and latency tiny.</li>
              <li><b>Trust as a moat.</b> Not storing data removes the biggest objection in healthcare, legal and finance.</li>
              <li><b>A platform path.</b> Patterns become rules: route to drive, accounting, EHR or case-management systems.</li>
            </ul>
          </div>
        </div>
      </section>

      {/* FINAL CTA */}
      <section className="lp-final">
        <div className="lp-wrap">
          <h2>Stop renaming files. Start emailing them.</h2>
          <p>Create your free account and file your first document in under two minutes.</p>
          <CTA user={user}>Start free, 10 emails a month</CTA>
        </div>
      </section>
    </div>
  );
}
