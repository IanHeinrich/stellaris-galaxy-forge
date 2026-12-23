//! The set-up every web request of the app's own shares. The updater has its own.

const USER_AGENT: &str = "stellaris-galaxy-forge";

/// A client that goes through the system's proxy and refuses plain HTTP.
pub fn client() -> reqwest::ClientBuilder {
    // As the updater does: without a provider, building the client panics.
    if rustls::crypto::CryptoProvider::get_default().is_none() {
        let _ = rustls::crypto::ring::default_provider().install_default();
    }
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .https_only(true)
}
