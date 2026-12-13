//! Firebase ID token verification (RS256) against Google's securetoken JWK set.
//!
//! Fetching/caching the JWKS is the caller's job; this module is pure so it can be tested.

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use rsa::{BigUint, Pkcs1v15Sign, RsaPublicKey};
use serde::Deserialize;
use sha2::{Digest, Sha256};

pub const JWKS_URL: &str =
    "https://www.googleapis.com/service_accounts/v1/jwk/securetoken@system.gserviceaccount.com";

#[derive(Debug, PartialEq, Eq)]
pub enum AuthError {
    Malformed,
    UnsupportedAlg,
    UnknownKey,
    BadSignature,
    Expired,
    NotYetValid,
    WrongAudience,
    WrongIssuer,
    BadSubject,
}

#[derive(Deserialize)]
struct Header {
    alg: String,
    kid: Option<String>,
}

#[derive(Deserialize)]
struct Jwk {
    kid: String,
    kty: String,
    n: String,
    e: String,
}

#[derive(Deserialize)]
struct Jwks {
    keys: Vec<Jwk>,
}

#[derive(Deserialize)]
struct RawClaims {
    sub: Option<String>,
    aud: Option<String>,
    iss: Option<String>,
    exp: Option<i64>,
    iat: Option<i64>,
    auth_time: Option<i64>,
    email: Option<String>,
    email_verified: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claims {
    pub uid: String,
    pub email: Option<String>,
    pub email_verified: bool,
}

pub fn verify(
    token: &str,
    jwks_json: &str,
    project_id: &str,
    now: i64,
) -> Result<Claims, AuthError> {
    const LEEWAY: i64 = 60;
    if token.len() > 8192 {
        return Err(AuthError::Malformed);
    }
    let mut parts = token.split('.');
    let (h, p, s) = (parts.next(), parts.next(), parts.next());
    let (Some(h), Some(p), Some(s), None) = (h, p, s, parts.next()) else {
        return Err(AuthError::Malformed);
    };

    let dec = |x: &str| URL_SAFE_NO_PAD.decode(x).map_err(|_| AuthError::Malformed);
    let header: Header = serde_json::from_slice(&dec(h)?).map_err(|_| AuthError::Malformed)?;
    if header.alg != "RS256" {
        return Err(AuthError::UnsupportedAlg);
    }
    let kid = header.kid.ok_or(AuthError::UnknownKey)?;
    let jwks: Jwks = serde_json::from_str(jwks_json).map_err(|_| AuthError::UnknownKey)?;
    let jwk = jwks
        .keys
        .iter()
        .find(|k| k.kid == kid && k.kty == "RSA")
        .ok_or(AuthError::UnknownKey)?;
    let key = RsaPublicKey::new(
        BigUint::from_bytes_be(&dec(&jwk.n).map_err(|_| AuthError::UnknownKey)?),
        BigUint::from_bytes_be(&dec(&jwk.e).map_err(|_| AuthError::UnknownKey)?),
    )
    .map_err(|_| AuthError::UnknownKey)?;

    let signature = dec(s)?;
    let digest = Sha256::digest(format!("{h}.{p}").as_bytes());
    key.verify(Pkcs1v15Sign::new::<Sha256>(), &digest, &signature)
        .map_err(|_| AuthError::BadSignature)?;

    let c: RawClaims = serde_json::from_slice(&dec(p)?).map_err(|_| AuthError::Malformed)?;
    let exp = c.exp.ok_or(AuthError::Malformed)?;
    if exp + LEEWAY < now {
        return Err(AuthError::Expired);
    }
    if c.iat.ok_or(AuthError::Malformed)? > now + LEEWAY || c.auth_time.unwrap_or(0) > now + LEEWAY
    {
        return Err(AuthError::NotYetValid);
    }
    if c.aud.as_deref() != Some(project_id) {
        return Err(AuthError::WrongAudience);
    }
    if c.iss.as_deref() != Some(&format!("https://securetoken.google.com/{project_id}")) {
        return Err(AuthError::WrongIssuer);
    }
    let uid = c
        .sub
        .filter(|s| !s.is_empty() && s.len() <= 128)
        .ok_or(AuthError::BadSubject)?;
    Ok(Claims {
        uid,
        email: c.email,
        email_verified: c.email_verified.unwrap_or(false),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rsa::pkcs1v15::SigningKey;
    use rsa::signature::{SignatureEncoding, Signer};
    use rsa::traits::PublicKeyParts;
    use rsa::RsaPrivateKey;

    const PROJECT: &str = "emailsnap-test";
    const NOW: i64 = 1_800_000_000;

    struct Fixture {
        jwks: String,
        sk: SigningKey<Sha256>,
    }

    fn fixture(kid: &str) -> Fixture {
        let mut rng = rand::thread_rng();
        let sk = RsaPrivateKey::new(&mut rng, 1024).unwrap();
        let pk = sk.to_public_key();
        let jwks = serde_json::json!({"keys":[{"kid":kid,"kty":"RSA","alg":"RS256","use":"sig",
            "n":URL_SAFE_NO_PAD.encode(pk.n().to_bytes_be()),"e":URL_SAFE_NO_PAD.encode(pk.e().to_bytes_be())}]});
        Fixture {
            jwks: jwks.to_string(),
            sk: SigningKey::<Sha256>::new(sk),
        }
    }

    fn token(f: &Fixture, kid: &str, alg: &str, claims: serde_json::Value) -> String {
        let h = URL_SAFE_NO_PAD
            .encode(serde_json::json!({"alg":alg,"kid":kid,"typ":"JWT"}).to_string());
        let p = URL_SAFE_NO_PAD.encode(claims.to_string());
        let sig = f.sk.sign(format!("{h}.{p}").as_bytes());
        format!("{h}.{p}.{}", URL_SAFE_NO_PAD.encode(sig.to_bytes()))
    }

    fn good() -> serde_json::Value {
        serde_json::json!({"sub":"user-1","aud":PROJECT,"iss":format!("https://securetoken.google.com/{PROJECT}"),
            "exp":NOW+3600,"iat":NOW-10,"auth_time":NOW-10,"email":"a@b.com","email_verified":true})
    }

    #[test]
    fn valid_and_invalid() {
        let f = fixture("k1");
        let ok = verify(&token(&f, "k1", "RS256", good()), &f.jwks, PROJECT, NOW).unwrap();
        assert_eq!(ok.uid, "user-1");
        assert!(ok.email_verified);

        let mut c = good();
        c["exp"] = (NOW - 3600).into();
        assert_eq!(
            verify(&token(&f, "k1", "RS256", c), &f.jwks, PROJECT, NOW),
            Err(AuthError::Expired)
        );

        let mut c = good();
        c["aud"] = "other".into();
        assert_eq!(
            verify(&token(&f, "k1", "RS256", c), &f.jwks, PROJECT, NOW),
            Err(AuthError::WrongAudience)
        );

        let mut c = good();
        c["iss"] = "https://evil.example".into();
        assert_eq!(
            verify(&token(&f, "k1", "RS256", c), &f.jwks, PROJECT, NOW),
            Err(AuthError::WrongIssuer)
        );

        let mut c = good();
        c["sub"] = "".into();
        assert_eq!(
            verify(&token(&f, "k1", "RS256", c), &f.jwks, PROJECT, NOW),
            Err(AuthError::BadSubject)
        );

        let mut c = good();
        c["iat"] = (NOW + 9999).into();
        assert_eq!(
            verify(&token(&f, "k1", "RS256", c), &f.jwks, PROJECT, NOW),
            Err(AuthError::NotYetValid)
        );
    }

    #[test]
    fn bad_signature_alg_kid_and_shape() {
        let f = fixture("k1");
        let other = fixture("k1");
        // signed by a different key but same kid
        assert_eq!(
            verify(&token(&other, "k1", "RS256", good()), &f.jwks, PROJECT, NOW),
            Err(AuthError::BadSignature)
        );
        // alg none / HS256 are refused
        assert_eq!(
            verify(&token(&f, "k1", "none", good()), &f.jwks, PROJECT, NOW),
            Err(AuthError::UnsupportedAlg)
        );
        assert_eq!(
            verify(&token(&f, "k1", "HS256", good()), &f.jwks, PROJECT, NOW),
            Err(AuthError::UnsupportedAlg)
        );
        // unknown kid
        assert_eq!(
            verify(&token(&f, "zzz", "RS256", good()), &f.jwks, PROJECT, NOW),
            Err(AuthError::UnknownKey)
        );
        // tampered payload
        let t = token(&f, "k1", "RS256", good());
        let mut parts: Vec<&str> = t.split('.').collect();
        let forged = URL_SAFE_NO_PAD.encode(good().to_string().replace("user-1", "admin"));
        parts[1] = &forged;
        assert_eq!(
            verify(&parts.join("."), &f.jwks, PROJECT, NOW),
            Err(AuthError::BadSignature)
        );
        for bad in ["", "a.b", "a.b.c.d", "....", "x.y.z"] {
            assert_eq!(
                verify(bad, &f.jwks, PROJECT, NOW),
                Err(AuthError::Malformed),
                "{bad}"
            );
        }
    }
}
