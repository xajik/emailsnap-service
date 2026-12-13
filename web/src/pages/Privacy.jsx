export default function Privacy() {
  return (
    <article className="card prose">
      <h1>Privacy Policy</h1>
      <p>Last updated: 13.12.2026</p>

      <h2>What we do</h2>
      <p>EmailSnap receives an email you send from an address you have verified, reads its attachments, and replies to you with the attachments renamed using the pattern you chose and, optionally, a short summary.</p>

      <h2>What we do not store</h2>
      <p>The email, its attachments, the text extracted from them and the summary are processed <b>in memory only</b> and discarded when the reply has been sent. We keep no copy and no log of their content.</p>

      <h2>What we do store</h2>
      <ul>
        <li>Your account (Firebase user id) and the email you signed up with, managed by Google Firebase Authentication.</li>
        <li>Your settings: file name pattern and the summary option.</li>
        <li>The sender addresses you verified.</li>
        <li>Daily counters used for abuse protection. Counters contain no content.</li>
      </ul>
      <p>You can delete your account in the dashboard, which removes all of the above from our database.</p>

      <h2>Processing providers</h2>
      <p>Text recognition and summaries run on Cloudflare Workers AI inside Cloudflare's network. Sign-in is provided by Google Firebase Authentication. We use Google Analytics for Firebase to count page views and key actions (for example "sign up"); these events never contain email addresses, file names or document content.</p>

      <h2>Security</h2>
      <p>Only verified senders are processed. Attachments are limited to PDF and common image formats and are rejected if they contain active content. Text is screened for attempts to manipulate the AI. No system is perfectly secure, so please avoid sending documents you cannot afford to expose.</p>

      <h2>Contact</h2>
      <p>Questions or deletion requests: reply to any EmailSnap message or use the delete option in your dashboard.</p>
    </article>
  );
}
