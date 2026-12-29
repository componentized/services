use std::fmt::Display;

use exports::componentized::services::credential_admin::{Credentials, Error, Guest, ServiceId};
use wasi::logging::logging::{log, Level};

pub(crate) struct StubCredentialAdmin;

impl Guest for StubCredentialAdmin {
    async fn publish(id: ServiceId, credentials: Credentials) -> Result<(), Error> {
        log(
            Level::Info,
            "credential-admin",
            &format!("publish id={id} credentials={credentials:?}"),
        );
        Ok(())
    }

    async fn destroy(id: ServiceId) -> Result<(), Error> {
        log(Level::Info, "credential-admin", &format!("destroy id={id}"));
        Ok(())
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
    world: "stub-credential-admin",
    generate_all
});

export!(StubCredentialAdmin);
