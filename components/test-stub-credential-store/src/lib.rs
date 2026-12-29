use exports::componentized::services::credential_store::{Credentials, Error, Guest, ServiceId};
use wasi::logging::logging::{log, Level};

pub(crate) struct StubCredentialStore;

impl Guest for StubCredentialStore {
    async fn fetch(id: ServiceId) -> Result<Credentials, Error> {
        log(Level::Info, "credential-store", &format!("fetch id={id}"));
        Ok(Credentials::new())
    }
}

wit_bindgen::generate!({
    path: "../../tests/wit",
    world: "stub-credential-store",
    generate_all
});

export!(StubCredentialStore);
