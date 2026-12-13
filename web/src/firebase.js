import { initializeApp } from "firebase/app";
import { getAuth, GoogleAuthProvider } from "firebase/auth";
import { getAnalytics, isSupported, logEvent } from "firebase/analytics";

// These values identify the Firebase project and are public by design (they are shipped to every
// browser). Access is enforced by Firebase Auth + server-side token verification, not by hiding them.
const firebaseConfig = {
  apiKey: "AIzaSyBcoW2HDMBzKnUkXFw8YNUAeBr8Ft-cUkU",
  authDomain: "emailsnap-21302.firebaseapp.com",
  projectId: "emailsnap-21302",
  storageBucket: "emailsnap-21302.firebasestorage.app",
  messagingSenderId: "475080351690",
  appId: "1:475080351690:web:833057f43ae0667699b933",
  measurementId: "G-EDLK717YMD",
};

export const app = initializeApp(firebaseConfig);
export const auth = getAuth(app);
export const googleProvider = new GoogleAuthProvider();

let analytics = null;
isSupported()
  .then((ok) => {
    if (ok) analytics = getAnalytics(app);
  })
  .catch(() => {});

/** Product analytics only. Never pass email addresses, file names or document content. */
export function track(name, params = {}) {
  if (analytics) logEvent(analytics, name, params);
}
