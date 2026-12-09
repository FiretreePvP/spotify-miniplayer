pub fn generate_random_string(length: usize) -> String {
    use random_string::generate;
    let charset = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    generate(length, charset)
}

pub fn sha256(plain: impl AsRef<[u8]>) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(plain.as_ref());
    hasher.finalize().into()
}

pub fn base64encode(input: &[u8]) -> String {
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
    URL_SAFE_NO_PAD.encode(input)
}

pub fn build_auth_url(
    client_id: &str,
    redirect_uri: &str,
    scope: &str,
    code_challenge: &str,
) -> String {
    use url::Url;
    let mut url = Url::parse("https://accounts.spotify.com/authorize").unwrap();

    url.query_pairs_mut()
        .append_pair("response_type", "code")
        .append_pair("client_id", client_id)
        .append_pair("scope", scope)
        .append_pair("code_challenge_method", "S256")
        .append_pair("code_challenge", code_challenge)
        .append_pair("redirect_uri", redirect_uri);

    url.to_string()
}
