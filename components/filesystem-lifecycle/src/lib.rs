use componentized::services::credential_admin::{destroy, publish};
use componentized::services::types::{
    Credentials, Error, Requests, Scope, ServiceBindingId, ServiceId, ServiceInstanceId, Tier,
};
use exports::componentized::services::lifecycle::Guest as Lifecycle;
use jiff::{tz::TimeZone, Timestamp};
use std::fmt::Display;
use std::path::PathBuf;
use wasi::clocks::system_clock::{now, Instant};

mod fs;

const PATH_KEY: &str = "path";
const PATH_DEFAULT: &str = "services";
const INSTANCES_PATH_COMPONENT: &str = "instances";
const BINDINGS_PATH_COMPONENT: &str = "bindings";
const DATA_PATH_COMPONENT: &str = "data";

#[derive(Debug, Clone)]
struct FilesystemService {}

fn check_id(id: &ServiceId) -> Result<(), Error> {
    let id = id.to_string();
    // allow only JWT-safe characters: [A-Za-z0-9_.-]+
    let valid_chars = !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'));
    // reject relative path segments, which are composed of valid chars
    if !valid_chars || id == "." || id == ".." || id.starts_with('.') {
        Err(Error::from(format!("invalid id '{id}'")))?
    }
    Ok(())
}

impl FilesystemService {
    fn get_instance_path(instance_id: ServiceInstanceId) -> Result<PathBuf, Error> {
        let base_path = wasi::config::store::get(PATH_KEY)
            .map_err(|e| Error::from(e.to_string()))?
            .unwrap_or(String::from(PATH_DEFAULT));

        Ok(PathBuf::new()
            .join(base_path)
            .join(INSTANCES_PATH_COMPONENT)
            .join(instance_id.to_string()))
    }
    fn get_data_path(instance_id: ServiceInstanceId) -> Result<PathBuf, Error> {
        Ok(FilesystemService::get_instance_path(instance_id)?.join(DATA_PATH_COMPONENT))
    }
    fn get_bindings_path(instance_id: ServiceInstanceId) -> Result<PathBuf, Error> {
        Ok(FilesystemService::get_instance_path(instance_id)?.join(BINDINGS_PATH_COMPONENT))
    }
    fn get_binding_path(
        instance_id: ServiceInstanceId,
        binding_id: ServiceBindingId,
    ) -> Result<PathBuf, Error> {
        Ok(FilesystemService::get_bindings_path(instance_id)?.join(binding_id.to_string()))
    }
}

impl Lifecycle for FilesystemService {
    async fn provision(
        instance_id: ServiceInstanceId,
        type_: String,
        tier: Option<Tier>,
        requests: Option<Requests>,
    ) -> Result<(), Error> {
        check_id(&instance_id.clone().into())?;

        if type_ != "filesystem" {
            Err(Error::from("only 'filesystem' types are supported"))?;
        }

        if tier.is_some() {
            Err(Error::from("tier is not supported"))?;
        }
        if requests.is_some() {
            Err(Error::from("requests are not supported"))?;
        }

        fs::create_dir_all(
            &FilesystemService::get_data_path(instance_id.clone())?.to_string_lossy(),
        )
        .await?;
        fs::create_dir_all(
            &FilesystemService::get_bindings_path(instance_id.clone())?.to_string_lossy(),
        )
        .await?;

        Ok(())
    }

    async fn update(
        instance_id: ServiceInstanceId,
        tier: Option<Tier>,
        requests: Option<Requests>,
    ) -> Result<(), Error> {
        check_id(&instance_id.clone().into())?;

        if tier.is_some() {
            Err(Error::from("tier is not supported"))?;
        }
        if requests.is_some() {
            Err(Error::from("requests are not supported"))?;
        }

        // nothing is updatable
        Ok(())
    }

    async fn destroy(instance_id: ServiceInstanceId, retain: Option<bool>) -> Result<(), Error> {
        check_id(&instance_id.clone().into())?;

        fs::remove_dir(
            &FilesystemService::get_bindings_path(instance_id.clone())?.to_string_lossy(),
        )
        .await?;

        if retain.unwrap_or(false) {
            return Ok(());
        }

        fs::remove_dir_all(
            &FilesystemService::get_instance_path(instance_id.clone())?.to_string_lossy(),
        )
        .await?;

        Ok(())
    }

    async fn bind(
        binding_id: ServiceBindingId,
        instance_id: ServiceInstanceId,
        scopes: Option<Vec<Scope>>,
    ) -> Result<(), Error> {
        check_id(&binding_id.clone().into())?;
        check_id(&instance_id.clone().into())?;

        if scopes.is_some() {
            Err(Error::from("scopes are not supported"))?;
        }

        let credentials = Credentials::from([
            (String::from("type"), String::from("filesystem")),
            (
                String::from("path"),
                FilesystemService::get_binding_path(instance_id.clone(), binding_id.clone())?
                    .into_os_string()
                    .into_string()
                    .unwrap(),
            ),
            (String::from("instance-id"), instance_id.to_string()),
            (String::from("binding-id"), binding_id.to_string()),
            (String::from("issued-at"), now().to_string()),
        ]);

        fs::symlink(
            "../data",
            &FilesystemService::get_binding_path(instance_id.clone(), binding_id.clone())?
                .to_string_lossy(),
        )
        .await?;
        publish(binding_id.into(), credentials).await?;

        Ok(())
    }

    async fn unbind(
        binding_id: ServiceBindingId,
        instance_id: ServiceInstanceId,
    ) -> Result<(), Error> {
        check_id(&binding_id.clone().into())?;
        check_id(&instance_id.clone().into())?;

        destroy(binding_id.clone().into()).await?;
        fs::remove_file(
            &FilesystemService::get_binding_path(instance_id, binding_id)?.to_string_lossy(),
        )
        .await
    }

    async fn list_bindings(instance_id: ServiceInstanceId) -> Result<Vec<ServiceBindingId>, Error> {
        let dir_entries =
            fs::read_dir(&FilesystemService::get_bindings_path(instance_id)?.to_string_lossy())
                .await?;
        let binding_ids = dir_entries
            .iter()
            .map(|id| ServiceBindingId::Binding(id.to_string()))
            .collect();
        Ok(binding_ids)
    }
}

impl Display for Instant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let dt = TimeZone::UTC
            .to_datetime(Timestamp::new(self.seconds, self.nanoseconds as i32).unwrap_or_default());
        f.write_fmt(format_args!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
            dt.year(),
            dt.month(),
            dt.day(),
            dt.hour(),
            dt.minute(),
            dt.second(),
        ))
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

impl Display for ServiceBindingId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ServiceBindingId::Binding(id) => f.write_str(&id),
        }
    }
}

impl Display for ServiceInstanceId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ServiceInstanceId::Instance(id) => f.write_str(&id),
        }
    }
}

impl From<ServiceBindingId> for ServiceId {
    fn from(value: ServiceBindingId) -> Self {
        match value {
            ServiceBindingId::Binding(id) => Self::Binding(id),
        }
    }
}

impl From<ServiceInstanceId> for ServiceId {
    fn from(value: ServiceInstanceId) -> Self {
        match value {
            ServiceInstanceId::Instance(id) => Self::Instance(id),
        }
    }
}

wit_bindgen::generate!({
    path: "../wit",
    world: "filesystem-lifecycle",
    features: ["clocks-timezone"],
    generate_all
});

export!(FilesystemService);

#[test]
fn rejects_paths_as_ids() {
    for id in [
        "",
        ".",
        "..",
        "../other",
        "..\\other",
        "a/b",
        "a b",
        "a\0b",
        "é",
        "a+b",
        "...",
        ".hidden",
    ] {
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
