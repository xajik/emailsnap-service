import { auth } from "./firebase";

async function call(method, path, body) {
  const user = auth.currentUser;
  if (!user) throw new Error("Not signed in");
  const token = await user.getIdToken();
  const res = await fetch(path, {
    method,
    headers: { Authorization: `Bearer ${token}`, ...(body ? { "Content-Type": "application/json" } : {}) },
    body: body ? JSON.stringify(body) : undefined,
  });
  const data = await res.json().catch(() => ({}));
  if (!res.ok) throw new Error(data.error || `Request failed (${res.status})`);
  return data;
}

export const getMe = () => call("GET", "/api/me");
export const saveSettings = (pattern, include_summary) => call("PUT", "/api/settings", { pattern, include_summary });
export const addSender = (email) => call("POST", "/api/senders", { email });
export const verifySender = (email, code) => call("POST", "/api/senders/verify", { email, code });
export const removeSender = (email) => call("DELETE", `/api/senders/${encodeURIComponent(email)}`);
export const deleteAccount = () => call("DELETE", "/api/me");
