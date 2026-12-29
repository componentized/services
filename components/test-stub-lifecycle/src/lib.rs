use std::fmt::Display;
use std::vec;

use componentized::services::credential_admin;
use componentized::services::types::{Requests, Scope, Tier};
use componentized::services::types::{
    Error, ServiceId, ServiceBindingId, ServiceInstanceId,
};
use exports::componentized::services::lifecycle::Guest as Lifecycle;
use wasi::logging::logging::{log, Level};

use crate::componentized::services::credential_admin::Credentials;

#[derive(Debug, Clone)]
struct StubService {}

impl Lifecycle for StubService {
    async fn provision(
        instance_id: ServiceInstanceId,
        type_: String,
        tier: Option<Tier>,
        requests: Option<Requests>,
    ) -> Result<(), Error> {
        log(Level::Info, "lifecycle", &format!("provision: instance-id={instance_id} type={type_} tier={tier:?} requests={requests:?}"));

        Ok(())
    }

    async fn update(
        instance_id: ServiceInstanceId,
        tier: Option<Tier>,
        requests: Option<Requests>,
    ) -> Result<(), Error> {
        log(
            Level::Info,
            "lifecycle",
            &format!("update: instance-id={instance_id} tier={tier:?} requests={requests:?}"),
        );
        Ok(())
    }

    async fn destroy(instance_id: ServiceInstanceId, retain: Option<bool>) -> Result<(), Error> {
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
        credential_admin::destroy(binding_id.clone().into()).await?;
        log(
            Level::Info,
            "lifecycle",
            &format!("unbind: binding-id={binding_id} instance-id={instance_id}"),
        );
        Ok(())
    }

    async fn list_bindings(instance_id: ServiceInstanceId) -> Result<Vec<ServiceBindingId>, Error> {
        log(
            Level::Info,
            "lifecycle",
            &format!("list-bindings: instance-id={instance_id}"),
        );
        Ok(vec![])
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
