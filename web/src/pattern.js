// Client-side preview of the filename pattern. The server is authoritative.
const DATE_TOKENS = { dd: (d) => String(d.getDate()).padStart(2, "0"), mm: (d) => String(d.getMonth() + 1).padStart(2, "0"), yyyy: (d) => String(d.getFullYear()), yyy: (d) => String(d.getFullYear()), yy: (d) => String(d.getFullYear() % 100).padStart(2, "0") };
const SAMPLES = ["john", "smith", "diabetes", "type2", "report", "invoice"];

export function validatePattern(p) {
  const t = p.trim();
  if (!t) return "Pattern is empty";
  if (t.length > 100) return "Pattern is too long (max 100)";
  if (!/^[\p{L}\p{N}_\-. ]+$/u.test(t)) return "Use only letters, digits, spaces, _ - and .";
  if (!/[\p{L}\p{N}]/u.test(t)) return "Pattern needs at least one word";
  return null;
}

export function previewPattern(p, date = new Date()) {
  let i = 0;
  return p
    .trim()
    .replace(/[\p{L}\p{N}]+/gu, (w) => {
      const f = DATE_TOKENS[w.toLowerCase()];
      return f ? f(date) : SAMPLES[i++ % SAMPLES.length];
    })
    .replace(/ +/g, "_");
}
