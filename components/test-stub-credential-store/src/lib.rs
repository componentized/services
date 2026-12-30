use std::fmt::Display;

use exports::componentized::services::credential_store::{Credentials, Error, Guest, ServiceId};
use wasi::logging::logging::{log, Level};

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

pub(crate) struct StubCredentialStore;

impl Guest for StubCredentialStore {
    async fn fetch(id: ServiceId) -> Result<Credentials, Error> {
        check_id(&id)?;

        log(Level::Info, "credential-store", &format!("fetch id={id}"));
        Ok(Credentials::new())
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
    path: "../../tests/wit",
    world: "stub-credential-store",
    generate_all
});

export!(StubCredentialStore);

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
