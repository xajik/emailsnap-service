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
          <Link to="/" className="brand"><img className="logo" src="/icon.svg" alt="" width="28" height="28" /> EmailSnap</Link>
          {isHome && (
            <div className="home-links">
              <a href="#how">How it works</a>
              <a href="#usecases">Use cases</a>
            </div>
          )}
          <nav aria-label="Account">
            {user ? (
              <>
                <Link to="/app">Dashboard</Link>
                <button className="link" onClick={() => signOut(auth)}>Sign out</button>
              </>
            ) : (
              <>
                <Link to="/login">Log in</Link>
                {isHome && <Link className="nav-cta" to="/login">Start free</Link>}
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
            <p>EmailSnap processes documents in memory and keeps no copy.</p>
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
