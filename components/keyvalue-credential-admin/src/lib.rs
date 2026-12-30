use std::fmt::Display;

use exports::componentized::services::credential_admin::{Credentials, Error, Guest, ServiceId};
use serde_json;
use wasmcloud::keyvalue::store::{open, Bucket};

const BUCKET_KEY: &str = "bucket";
const BUCKET_DEFAULT: &str = "bindings";

fn check_id(id: &ServiceId) -> Result<(), Error> {
    let id = id.to_string();
    // allow only JWT-safe characters: [A-Za-z0-9_.-]+
    let valid_chars = !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'));
    if !valid_chars {
        Err(Error::from(format!("invalid id '{id}'")))?
    }
    Ok(())
}

pub(crate) struct KeyvalueCredentialAdmin;

impl KeyvalueCredentialAdmin {
    async fn get_bucket() -> Result<Bucket, Error> {
        let bucket_id = wasi::config::store::get(BUCKET_KEY)
            .map_err(Self::map_config_err)?
            .unwrap_or(String::from(BUCKET_DEFAULT));
        open(bucket_id).await.map_err(Self::map_keyvalue_err)
    }

    fn map_keyvalue_err(e: wasmcloud::keyvalue::store::Error) -> Error {
        match e {
            wasmcloud::keyvalue::types::Error::NoSuchStore => {
                Error::from("keyvalue: no-such-store")
            }
            wasmcloud::keyvalue::types::Error::AccessDenied => {
                Error::from("keyvalue: access-denied")
            }
            wasmcloud::keyvalue::types::Error::InvalidArgument => {
                Error::from("keyvalue: invalid-argument")
            }
            wasmcloud::keyvalue::types::Error::PreconditionFailed => {
                Error::from("keyvalue: precondition-failed")
            }
            wasmcloud::keyvalue::types::Error::Timeout => Error::from("keyvalue: timeout"),
            wasmcloud::keyvalue::types::Error::StoreUnavailable => {
                Error::from("keyvalue: store-unavailable")
            }
            wasmcloud::keyvalue::types::Error::QuotaExceeded => {
                Error::from("keyvalue: quota-exceeded")
            }
            wasmcloud::keyvalue::types::Error::Other(msg) => {
                Error::from(format!("keyvalue: {msg}"))
            }
        }
    }

    fn map_config_err(e: wasi::config::store::Error) -> Error {
        match e {
            wasi::config::store::Error::Upstream(msg) => {
                Error::from(format!("Upstream Error: {msg}"))
            }
            wasi::config::store::Error::Io(msg) => Error::from(format!("Io Error: {msg}")),
        }
    }

    fn map_serde_err(e: serde_json::Error) -> Error {
        Error::from(format!("JSON Error: {e}"))
    }
}

impl Guest for KeyvalueCredentialAdmin {
    async fn publish(id: ServiceId, credentials: Credentials) -> Result<(), Error> {
        check_id(&id)?;

        let creds = serde_json::to_vec(&credentials).map_err(Self::map_serde_err)?;

        Self::get_bucket()
            .await?
            .set(id.to_string(), creds, None)
            .await
            .map_err(Self::map_keyvalue_err)
    }

    async fn destroy(id: ServiceId) -> Result<(), Error> {
        check_id(&id)?;

        Self::get_bucket()
            .await?
            .delete(id.to_string())
            .await
            .map_err(Self::map_keyvalue_err)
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
    world: "keyvalue-credential-admin",
    features: ["clocks-timezone"],
    generate_all
});

export!(KeyvalueCredentialAdmin);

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
