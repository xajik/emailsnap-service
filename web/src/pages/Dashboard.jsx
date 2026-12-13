import { useCallback, useEffect, useState } from "react";
import { deleteUser } from "firebase/auth";
import { addSender, deleteAccount, getMe, removeSender, saveSettings, verifySender } from "../api";
import { previewPattern, validatePattern } from "../pattern";
import { track } from "../firebase";

export default function Dashboard({ user }) {
  const [me, setMe] = useState(null);
  const [err, setErr] = useState("");

  const load = useCallback(async () => {
    try {
      setMe(await getMe());
      setErr("");
    } catch (e) {
      setErr(e.message);
    }
  }, []);
  useEffect(() => { load(); }, [load]);

  if (err && !me) return <p className="error">{err} <button className="link" onClick={load}>Retry</button></p>;
  if (!me) return <p className="muted">Loading…</p>;

  const step = me.senders.length === 0 ? 1 : 2;
  return (
    <div className="stack">
      <h1>Set up EmailSnap</h1>
      <ol className="steps">
        <li className={step === 1 ? "on" : "done"}>1. Verify your email</li>
        <li className="on">2. Choose file name &amp; summary</li>
        <li className={step === 2 ? "on" : ""}>3. Send a document</li>
      </ol>
      <Senders me={me} reload={load} />
      <Settings me={me} reload={load} />
      <Usage me={me} />
      <Danger user={user} />
    </div>
  );
}

function Senders({ me, reload }) {
  const [email, setEmail] = useState("");
  const [code, setCode] = useState("");
  const [pending, setPending] = useState(null);
  const [msg, setMsg] = useState("");
  const [busy, setBusy] = useState(false);

  async function act(fn, ok) {
    setBusy(true);
    setMsg("");
    try {
      await fn();
      if (ok) setMsg(ok);
    } catch (e) {
      setMsg(e.message);
    } finally {
      setBusy(false);
    }
  }

  return (
    <section className="card">
      <h2>Your sender addresses</h2>
      <p className="muted">Only mail <b>from</b> these addresses is processed, and replies go only to them.</p>
      <ul className="list">
        {me.senders.map((s) => (
          <li key={s}>
            <span>{s}</span>
            <button className="link danger" onClick={() => act(async () => { await removeSender(s); await reload(); })}>Remove</button>
          </li>
        ))}
        {me.senders.length === 0 && <li className="muted">No verified address yet.</li>}
      </ul>
      {!pending ? (
        <form onSubmit={(e) => { e.preventDefault(); act(async () => { await addSender(email); setPending(email); setCode(""); }, "We sent a 6-digit code to that address."); }}>
          <label>Add an address<input type="email" required value={email} onChange={(e) => setEmail(e.target.value)} placeholder="you@example.com" /></label>
          <button className="btn" disabled={busy}>Send code</button>
        </form>
      ) : (
        <form onSubmit={(e) => { e.preventDefault(); act(async () => { await verifySender(pending, code); track("sender_verified"); setPending(null); setEmail(""); await reload(); }, "Verified."); }}>
          <label>Code sent to {pending}<input inputMode="numeric" pattern="[0-9]{6}" maxLength={6} required value={code} onChange={(e) => setCode(e.target.value)} autoComplete="one-time-code" /></label>
          <button className="btn" disabled={busy}>Verify</button>{" "}
          <button type="button" className="link" onClick={() => setPending(null)}>Use another address</button>
        </form>
      )}
      {msg && <p className="note" role="status">{msg}</p>}
    </section>
  );
}

function Settings({ me, reload }) {
  const [pattern, setPattern] = useState(me.pattern);
  const [summary, setSummary] = useState(me.include_summary);
  const [msg, setMsg] = useState("");
  const invalid = validatePattern(pattern);

  async function save(e) {
    e.preventDefault();
    try {
      await saveSettings(pattern.trim(), summary);
      track("settings_saved", { include_summary: summary });
      setMsg("Saved.");
      reload();
    } catch (er) {
      setMsg(er.message);
    }
  }

  return (
    <section className="card">
      <h2>File name &amp; reply</h2>
      <form onSubmit={save}>
        <label>
          File name pattern
          <input value={pattern} onChange={(e) => { setPattern(e.target.value); setMsg(""); }} maxLength={100} spellCheck={false} />
        </label>
        <p className="muted">
          Free form. Each word is filled from the document (a name, a condition, …). <code>dd</code>, <code>mm</code>, <code>yyyy</code> become the document date.
          Example: <code>name_surname_medical_condition_dd-mm-yyyy</code>
        </p>
        <p className={invalid ? "error" : "preview"}>{invalid || <>Preview: <code>{previewPattern(pattern)}.pdf</code></>}</p>
        <label className="check">
          <input type="checkbox" checked={summary} onChange={(e) => { setSummary(e.target.checked); setMsg(""); }} />
          Include a summary in the reply
        </label>
        <button className="btn" disabled={!!invalid}>Save</button>
      </form>
      {msg && <p className="note" role="status">{msg}</p>}
    </section>
  );
}

function Usage({ me }) {
  return (
    <section className="card">
      <h2>Send a document</h2>
      <p>Email a PDF, PNG, JPEG, WebP or TIFF file (up to 5 files, each at most 5 MB, PDFs at most 10 pages) from a verified address to:</p>
      <p className="address"><a href={`mailto:${me.inbox_address}`}>{me.inbox_address}</a></p>
      <div className="meter" aria-label="Free plan usage">
        <div className="meter-bar"><span style={{ width: `${Math.min(100, (me.usage.used / me.usage.limit) * 100)}%` }} /></div>
        <span className="muted">{me.usage.used} of {me.usage.limit} free emails used this month</span>
      </div>
      <p className="muted">You get a reply with the renamed file{me.include_summary ? " and a summary" : ""}. Your email is then gone from our side — nothing is stored.</p>
    </section>
  );
}

function Danger({ user }) {
  const [busy, setBusy] = useState(false);
  const [msg, setMsg] = useState("");
  async function remove() {
    if (!window.confirm("Delete your account and all settings? This cannot be undone.")) return;
    setBusy(true);
    try {
      await deleteAccount();
      await deleteUser(user);
    } catch (e) {
      setMsg(e.code === "auth/requires-recent-login" ? "Your settings were deleted. Please log in again and repeat to remove the login itself." : e.message);
      setBusy(false);
    }
  }
  return (
    <section className="card">
      <h2>Delete account</h2>
      <p className="muted">Removes your settings and verified addresses.</p>
      <button className="btn danger" onClick={remove} disabled={busy}>Delete my account</button>
      {msg && <p className="note">{msg}</p>}
    </section>
  );
}
