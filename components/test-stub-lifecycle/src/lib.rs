use std::fmt::Display;
use std::vec;

use componentized::services::credential_admin;
use componentized::services::types::{Error, ServiceBindingId, ServiceId, ServiceInstanceId};
use componentized::services::types::{Requests, Scope, Tier};
use exports::componentized::services::lifecycle::Guest as Lifecycle;
use wasi::logging::logging::{log, Level};

use crate::componentized::services::credential_admin::Credentials;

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

#[derive(Debug, Clone)]
struct StubService {}

impl Lifecycle for StubService {
    async fn provision(
        instance_id: ServiceInstanceId,
        type_: String,
        tier: Option<Tier>,
        requests: Option<Requests>,
    ) -> Result<(), Error> {
        check_id(&instance_id.clone().into())?;

        log(Level::Info, "lifecycle", &format!("provision: instance-id={instance_id} type={type_} tier={tier:?} requests={requests:?}"));

        Ok(())
    }

    async fn update(
        instance_id: ServiceInstanceId,
        tier: Option<Tier>,
        requests: Option<Requests>,
    ) -> Result<(), Error> {
        check_id(&instance_id.clone().into())?;

        log(
            Level::Info,
            "lifecycle",
            &format!("update: instance-id={instance_id} tier={tier:?} requests={requests:?}"),
        );
        Ok(())
    }

    async fn destroy(instance_id: ServiceInstanceId, retain: Option<bool>) -> Result<(), Error> {
        check_id(&instance_id.clone().into())?;

        log(
            Level::Info,
            "lifecycle",
            &format!("destroy: instance-id={instance_id} retain={retain:?}"),
        );

        Ok(())
    }

    async fn bind(
        binding_id: ServiceBindingId,
        instance_id: ServiceInstanceId,
        scopes: Option<Vec<Scope>>,
    ) -> Result<(), Error> {
        check_id(&binding_id.clone().into())?;
        check_id(&instance_id.clone().into())?;

        credential_admin::publish(binding_id.clone().into(), Credentials::new()).await?;
        log(
            Level::Info,
            "lifecycle",
            &format!("bind: instance-id={instance_id} binding-id={binding_id} scopes={scopes:?}"),
        );
        Ok(())
    }

    async fn unbind(
        binding_id: ServiceBindingId,
        instance_id: ServiceInstanceId,
    ) -> Result<(), Error> {
        check_id(&binding_id.clone().into())?;
        check_id(&instance_id.clone().into())?;

        credential_admin::destroy(binding_id.clone().into()).await?;
        log(
            Level::Info,
            "lifecycle",
            &format!("unbind: binding-id={binding_id} instance-id={instance_id}"),
        );
        Ok(())
    }

    async fn list_bindings(instance_id: ServiceInstanceId) -> Result<Vec<ServiceBindingId>, Error> {
        check_id(&instance_id.clone().into())?;

        log(
            Level::Info,
            "lifecycle",
            &format!("list-bindings: instance-id={instance_id}"),
        );
        Ok(vec![])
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
            Self::Binding(id) => f.write_str(&id),
        }
    }
}

impl Display for ServiceInstanceId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Instance(id) => f.write_str(&id),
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
    path: "../../tests/wit",
    world: "stub-lifecycle",
    generate_all
});

export!(StubService);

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
