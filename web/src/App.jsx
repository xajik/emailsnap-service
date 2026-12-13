import { useEffect, useState } from "react";
import { Link, Navigate, Route, Routes, useLocation } from "react-router-dom";
import { onAuthStateChanged, signOut } from "firebase/auth";
import { auth, track } from "./firebase";
import Landing from "./pages/Landing.jsx";
import Login from "./pages/Login.jsx";
import Dashboard from "./pages/Dashboard.jsx";
import Privacy from "./pages/Privacy.jsx";

function useUser() {
  const [state, setState] = useState({ user: null, ready: false });
  useEffect(() => onAuthStateChanged(auth, (user) => setState({ user, ready: true })), []);
  return state;
}

export default function App() {
  const { user, ready } = useUser();
  const loc = useLocation();
  const isHome = loc.pathname === "/";
  useEffect(() => track("page_view", { page_path: loc.pathname }), [loc.pathname]);

  return (
    <>
      <header className={isHome ? "home-bar" : "bar"}>
        <div className={isHome ? "lp-wrap bar-inner home-bar-inner" : "bar-inner"}>
          <Link to="/" className="brand"><span className="logo" aria-hidden="true">✉</span> EmailSnap</Link>
          {isHome && (
            <nav className="home-sections" aria-label="Homepage sections">
              <a href="#how">How it works</a>
              <a href="#use-cases">Use cases</a>
              <a href="#pricing">Pricing</a>
            </nav>
          )}
          <nav className={isHome ? "home-account" : undefined} aria-label="Account">
            {user ? (
              <>
                <Link to="/app">Dashboard</Link>
                <button className="link" onClick={() => signOut(auth)}>Sign out</button>
              </>
            ) : (
              <>
                <Link to="/login">Log in</Link>
                {isHome && <Link className="lp-button" to="/login">Start free <span aria-hidden="true">↗</span></Link>}
              </>
            )}
          </nav>
        </div>
      </header>
      <main className={isHome ? "wide" : undefined}>
        <Routes>
          <Route path="/" element={<Landing user={user} />} />
          <Route path="/login" element={ready && user ? <Navigate to="/app" replace /> : <Login />} />
          <Route path="/app" element={!ready ? <p className="muted">Loading…</p> : user ? <Dashboard user={user} /> : <Navigate to="/login" replace />} />
          <Route path="/privacy" element={<Privacy />} />
          <Route path="*" element={<Navigate to="/" replace />} />
        </Routes>
      </main>
      {isHome ? (
        <footer className="home-footer">
          <div className="lp-wrap home-footer-inner">
            <Link to="/" className="brand"><span className="logo" aria-hidden="true">✉</span> EmailSnap</Link>
            <Link to="/privacy">Privacy policy</Link>
          </div>
        </footer>
      ) : (
        <footer className="foot">
          <Link to="/privacy">Privacy</Link> · Documents are processed in memory and never stored.
        </footer>
      )}
    </>
  );
}
