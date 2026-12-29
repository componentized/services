use exports::componentized::services::credential_store::{Credential, Error, Guest, ServiceId};
use std::collections::HashMap;
use std::path::PathBuf;

mod fs;

const PATH_KEY: &str = "path";
const PATH_DEFAULT: &str = "services";

pub(crate) struct FilesystemCredentialStore;

fn check_id(id: &str) -> Result<(), Error> {
    if id.is_empty() || id == "." || id == ".." || id.contains(['/', '\\']) {
        Err(Error::from(format!("invalid id '{id}'")))?;
    }
    Ok(())
}

impl FilesystemCredentialStore {
    fn get_credential_path(id: ServiceId) -> Result<PathBuf, Error> {
        check_id(&id)?;
        let base_path = wasi::config::store::get(PATH_KEY)
            .map_err(|e| Error::from(e.to_string()))?
            .unwrap_or(String::from(PATH_DEFAULT));

        Ok(PathBuf::new().join(base_path).join("credentials").join(id))
    }
}

impl Guest for FilesystemCredentialStore {
    async fn fetch(id: ServiceId) -> Result<Vec<Credential>, Error> {
        let path = FilesystemCredentialStore::get_credential_path(id)?;
        let bytes = fs::read(&path.to_string_lossy()).await?;
        let creds: HashMap<String, String> =
            serde_json::from_slice(bytes.as_slice()).map_err(|e| Error::from(e.to_string()))?;
        let creds = creds
            .iter()
            .map(|(k, v)| Credential {
                key: k.to_string(),
                value: v.to_string(),
            })
            .collect();
        Ok(creds)
    }
}

wit_bindgen::generate!({
    path: "../wit",
    world: "filesystem-credential-store",
    features: ["clocks-timezone"],
    generate_all
});

export!(FilesystemCredentialStore);

#[test]
fn rejects_paths_as_ids() {
    for id in ["", ".", "..", "../other", "..\\other"] {
        assert!(check_id(id).is_err());
    }
    assert!(check_id("binding-1").is_ok());
}
