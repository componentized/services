use std::fmt::Display;
use std::sync::OnceLock;

use componentized::services::credential_store::fetch;
use componentized::services::types::{Credentials, ServiceId};
use exports::componentized::secrets::store::{ErrorCode, Guest, Secret};
use wasi::config::store::{self as config};

const BINDING_ID_KEY: &str = "binding-id";

/// The credential values, or the error reading them, read once by the first `init`.
static SECRETS: OnceLock<Result<Credentials, ErrorCode>> = OnceLock::new();

fn check_id(id: &ServiceId) -> Result<(), ErrorCode> {
    let id = id.to_string();
    // allow only JWT-safe characters: [A-Za-z0-9_.-]+
    let valid_chars = !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'));
    if !valid_chars {
        Err(ErrorCode::Other(Some(format!("invalid id '{id}'"))))?
    }
    Ok(())
}

pub(crate) struct CredentialConfig {}

impl Guest for CredentialConfig {
    async fn init() -> Result<(), ErrorCode> {
        if SECRETS.get().is_none() {
            // never resolve the first init immediately, so callers handle init as async work
            wit_bindgen::yield_async().await;
        }
        SECRETS
            .get_or_init(
                || match config::get(BINDING_ID_KEY).map_err(config_err_map)? {
                    None => Err(ErrorCode::Other(Some(format!(
                        "config: must contain '{}'",
                        BINDING_ID_KEY
                    )))),
                    Some(binding_id) => wit_bindgen::block_on(async move {
                        let binding_id = ServiceId::Binding(binding_id);
                        check_id(&binding_id)?;
                        let credentials = fetch(binding_id).await.map_err(|message| {
                            ErrorCode::Other(Some(format!("credential-store: {message}")))
                        })?;

                        Ok(credentials)
                    }),
                },
            )
            .as_ref()
            .map(|_| ())
            .map_err(Clone::clone)
    }

    fn get(key: String) -> Result<Secret, ErrorCode> {
        let Some(Ok(secrets)) = SECRETS.get() else {
            return Err(ErrorCode::NotInitialized);
        };
        secrets
            .get(&key)
            .map(|value| Secret::String(value.clone()))
            .ok_or(ErrorCode::NotFound)
    }
}

fn config_err_map(err: config::Error) -> ErrorCode {
    match err {
        config::Error::Upstream(message) => {
            ErrorCode::Other(Some(format!("config: upstream {message}")))
        }
        config::Error::Io(message) => ErrorCode::Other(Some(format!("config: io {message}"))),
    }
}

impl Display for ServiceId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ServiceId::Instance(id) => f.write_str(&id),
            ServiceId::Binding(id) => f.write_str(&id),
        }
    }
}

wit_bindgen::generate!({
    path: "../wit",
    world: "credential-config",
    features: ["clocks-timezone"],
    generate_all
});

export!(CredentialConfig);

#[test]
fn rejects_paths_as_ids() {
    for id in ["", "a/b", "a b", "a\0b", "é", "a+b"] {
        assert!(
            check_id(&ServiceId::Binding(id.to_string())).is_err(),
            "expected err for {id}"
        );
        assert!(
            check_id(&ServiceId::Instance(id.to_string())).is_err(),
            "expected err for {id}"
        );
    }
    for id in [
        "binding-1",
        "a.b_c-D9",
        "123e4567-e89b-12d3-a456-426614174000",
    ] {
        assert!(
            check_id(&ServiceId::Binding(id.to_string())).is_ok(),
            "expected ok for {id}"
        );
        assert!(
            check_id(&ServiceId::Instance(id.to_string())).is_ok(),
            "expected ok for {id}"
        );
    }
}
