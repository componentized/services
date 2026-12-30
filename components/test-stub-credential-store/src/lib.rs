use std::fmt::Display;

use exports::componentized::services::credential_store::{Credentials, Error, Guest, ServiceId};
use wasi::logging::logging::{log, Level};

pub(crate) struct StubCredentialStore;

impl Guest for StubCredentialStore {
    async fn fetch(id: ServiceId) -> Result<Credentials, Error> {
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
