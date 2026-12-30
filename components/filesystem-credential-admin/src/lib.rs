use exports::componentized::services::credential_admin::{Credentials, Error, Guest, ServiceId};
use std::{
    fmt::Display,
    path::{Path, PathBuf},
};

mod fs;

const PATH_KEY: &str = "path";
const PATH_DEFAULT: &str = "services";

pub(crate) struct FilesystemCredentialAdmin;

fn check_id(id: &ServiceId) -> Result<(), Error> {
    let id: String = id.to_string();
    if id.is_empty() || id == "." || id == ".." || id.contains(['/', '\\']) {
        Err(Error::from(format!("invalid id '{id}'")))?;
    }
    Ok(())
}

impl FilesystemCredentialAdmin {
    fn get_path(id: ServiceId) -> Result<PathBuf, Error> {
        check_id(&id)?;
        let base_path = wasi::config::store::get(PATH_KEY)
            .map_err(|e| Error::from(e.to_string()))?
            .unwrap_or(String::from(PATH_DEFAULT));

        Ok(PathBuf::new().join(base_path).join("credentials").join(id))
    }
}

impl Guest for FilesystemCredentialAdmin {
    async fn publish(id: ServiceId, credentials: Credentials) -> Result<(), Error> {
        let creds = serde_json::to_string(&credentials).map_err(|e| Error::from(e.to_string()))?;

        let path = FilesystemCredentialAdmin::get_path(id)?;
        let mut dir = path.clone();
        dir.pop();
        fs::create_dir_all(&dir.to_string_lossy()).await?;
        fs::write(&path.to_string_lossy(), creds.into_bytes()).await
    }

    async fn destroy(id: ServiceId) -> Result<(), Error> {
        fs::remove_file(&FilesystemCredentialAdmin::get_path(id)?.to_string_lossy()).await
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

impl AsRef<Path> for ServiceId {
    fn as_ref(&self) -> &Path {
        match self {
            ServiceId::Instance(id) => id.as_ref(),
            ServiceId::Binding(id) => id.as_ref(),
        }
    }
}

wit_bindgen::generate!({
    path: "../wit",
    world: "filesystem-credential-admin",
    features: ["clocks-timezone"],
    generate_all
});

export!(FilesystemCredentialAdmin);

#[test]
fn rejects_paths_as_ids() {
    for id in ["", ".", "..", "../other", "..\\other"] {
        assert!(check_id(&ServiceId::Binding(id.to_string())).is_err());
        assert!(check_id(&ServiceId::Instance(id.to_string())).is_err());
    }
    assert!(check_id(&ServiceId::Binding("binding-1".to_string())).is_ok());
    assert!(check_id(&ServiceId::Instance("binding-1".to_string())).is_ok());
}
