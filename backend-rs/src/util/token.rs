use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use rand::rngs::OsRng;
use rand::RngCore;

fn random_url_token(bytes: usize, chars: usize) -> String {
    let mut buf = vec![0u8; bytes];
    OsRng.fill_bytes(&mut buf);
    let encoded = URL_SAFE_NO_PAD.encode(buf);
    encoded[..chars].to_string()
}

/// 12 random bytes, base64url, truncated to 16 chars. Matches the Java token shape.
pub fn generate_public_id() -> String {
    random_url_token(12, 16)
}

/// 24 random bytes, base64url, truncated to 32 chars. Used for host and participant tokens.
pub fn generate_host_token() -> String {
    random_url_token(24, 32)
}

pub fn generate_participant_token() -> String {
    random_url_token(24, 32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn is_url_alphabet(s: &str) -> bool {
        s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    }

    #[test]
    fn public_ids_have_the_java_shape() {
        let mut seen = HashSet::new();
        for _ in 0..1000 {
            let id = generate_public_id();
            assert_eq!(id.len(), 16);
            assert!(is_url_alphabet(&id));
            seen.insert(id);
        }
        assert_eq!(seen.len(), 1000, "tokens must be unique");
    }

    #[test]
    fn host_and_participant_tokens_are_32_chars() {
        for _ in 0..100 {
            let host = generate_host_token();
            let part = generate_participant_token();
            assert_eq!(host.len(), 32);
            assert_eq!(part.len(), 32);
            assert!(is_url_alphabet(&host));
            assert!(is_url_alphabet(&part));
        }
    }
}
