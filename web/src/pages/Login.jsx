import { useState } from "react";
import { createUserWithEmailAndPassword, signInWithEmailAndPassword, signInWithPopup, sendPasswordResetEmail } from "firebase/auth";
import { auth, googleProvider, track } from "../firebase";

function friendly(e) {
  const c = e?.code || "";
  if (c.includes("invalid-credential") || c.includes("wrong-password") || c.includes("user-not-found")) return "Wrong email or password.";
  if (c.includes("email-already-in-use")) return "An account with this email already exists. Try logging in.";
  if (c.includes("weak-password")) return "Password must be at least 6 characters.";
  if (c.includes("invalid-email")) return "That email address is not valid.";
  if (c.includes("popup-closed")) return "";
  if (c.includes("too-many-requests")) return "Too many attempts. Try again later.";
  return "Something went wrong. Please try again.";
}

export default function Login() {
  const [mode, setMode] = useState("signup");
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [msg, setMsg] = useState("");
  const [busy, setBusy] = useState(false);

  async function run(fn, event) {
    setBusy(true);
    setMsg("");
    try {
      await fn();
      track(event);
    } catch (e) {
      setMsg(friendly(e));
    } finally {
      setBusy(false);
    }
  }

  const submit = (ev) => {
    ev.preventDefault();
    run(
      () => (mode === "signup" ? createUserWithEmailAndPassword(auth, email, password) : signInWithEmailAndPassword(auth, email, password)),
      mode === "signup" ? "sign_up" : "login"
    );
  };

  const reset = async () => {
    if (!email) return setMsg("Enter your email first.");
    try {
      await sendPasswordResetEmail(auth, email);
    } catch { /* do not reveal whether the account exists */ }
    setMsg("If an account exists for that email, a reset link is on its way.");
  };

  return (
    <section className="card narrow">
      <h1>{mode === "signup" ? "Create your account" : "Log in"}</h1>
      <button className="btn google" disabled={busy} onClick={() => run(() => signInWithPopup(auth, googleProvider), "login")}>
        Continue with Google
      </button>
      <div className="or">or</div>
      <form onSubmit={submit}>
        <label>Email<input type="email" autoComplete="email" required value={email} onChange={(e) => setEmail(e.target.value)} /></label>
        <label>Password<input type="password" autoComplete={mode === "signup" ? "new-password" : "current-password"} required minLength={6} value={password} onChange={(e) => setPassword(e.target.value)} /></label>
        <button className="btn" disabled={busy}>{mode === "signup" ? "Create account" : "Log in"}</button>
      </form>
      {msg && <p className="error" role="alert">{msg}</p>}
      <p className="muted">
        {mode === "signup" ? "Already have an account?" : "New here?"}{" "}
        <button className="link" onClick={() => { setMode(mode === "signup" ? "login" : "signup"); setMsg(""); }}>
          {mode === "signup" ? "Log in" : "Create account"}
        </button>
        {mode === "login" && <> · <button className="link" onClick={reset}>Forgot password?</button></>}
      </p>
    </section>
  );
}
