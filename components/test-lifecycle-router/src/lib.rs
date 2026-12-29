use componentized::services::types::Credentials;
use componentized::services::types::{
    Error, Requests, Scope, ServiceId, ServiceBindingId, ServiceInstanceId, Tier,
};
use exports::componentized::services::lifecycle::Guest;

struct Lifecycle;

impl Lifecycle {
    fn get_lifecycle(type_: String) -> Result<LifeycleType, Error> {
        match type_.as_str() {
            "filesystem" => Ok(LifeycleType::Filesystem),
            "valkey" => Ok(LifeycleType::Keyvalue),
            _ => Err(Error::from(format!("Unknown type '{type_}'"))),
        }
    }
    async fn get_type_for_instance_id(instance_id: ServiceInstanceId) -> Result<String, Error> {
        let creds = componentized::services::credential_store::fetch(instance_id.into()).await?;
        match creds.get("type") {
            Some(_type) => Ok(_type.clone()),
            None => Err(Error::from("Instance credentials must contain type")),
        }
    }
    async fn get_type_for_binding_id(binding_id: ServiceBindingId) -> Result<String, Error> {
        let creds = componentized::services::credential_store::fetch(binding_id.into()).await?;
        match creds.get("type") {
            Some(_type) => Ok(_type.clone()),
            None => Err(Error::from("Binding credentials must contain type")),
        }
    }
}

enum LifeycleType {
    Filesystem,
    Keyvalue,
}

impl Guest for Lifecycle {
    async fn provision(
        instance_id: ServiceInstanceId,
        type_: String,
        tier: Option<Tier>,
        requests: Option<Requests>,
    ) -> Result<(), Error> {
        match Lifecycle::get_lifecycle(type_.clone())? {
            LifeycleType::Filesystem => {
                filesystem_lifecycle::provision(instance_id.clone(), type_.clone(), tier, requests)
                    .await
            }
            LifeycleType::Keyvalue => {
                keyvalue_lifecycle::provision(instance_id.clone(), type_.clone(), tier, requests)
                    .await
            }
        }?;
        componentized::services::credential_admin::publish(
            instance_id.into(),
            Credentials::from([
                ("type".to_string(), type_),
            ]),
        )
        .await?;
        Ok(())
    }

    async fn update(
        instance_id: ServiceInstanceId,
        tier: Option<Tier>,
        requests: Option<Requests>,
    ) -> Result<(), Error> {
        let type_ = Lifecycle::get_type_for_instance_id(instance_id.clone()).await?;
        match Lifecycle::get_lifecycle(type_.clone())? {
            LifeycleType::Filesystem => {
                filesystem_lifecycle::update(instance_id, tier, requests).await
            }
            LifeycleType::Keyvalue => keyvalue_lifecycle::update(instance_id, tier, requests).await,
        }
    }

    async fn destroy(instance_id: ServiceInstanceId, retain: Option<bool>) -> Result<(), Error> {
        let type_ = Lifecycle::get_type_for_instance_id(instance_id.clone()).await?;
        componentized::services::credential_admin::destroy(instance_id.clone().into()).await?;
        match Lifecycle::get_lifecycle(type_.clone())? {
            LifeycleType::Filesystem => {
                filesystem_lifecycle::destroy(instance_id.clone(), retain).await
            }
            LifeycleType::Keyvalue => {
                keyvalue_lifecycle::destroy(instance_id.clone(), retain).await
            }
        }
    }

    async fn bind(
        binding_id: ServiceBindingId,
        instance_id: ServiceInstanceId,
        scopes: Option<Vec<Scope>>,
    ) -> Result<(), Error> {
        let type_ = Lifecycle::get_type_for_instance_id(instance_id.clone()).await?;
        match Lifecycle::get_lifecycle(type_.clone())? {
            LifeycleType::Filesystem => {
                filesystem_lifecycle::bind(binding_id, instance_id, scopes).await
            }
            LifeycleType::Keyvalue => {
                keyvalue_lifecycle::bind(binding_id, instance_id, scopes).await
            }
        }
    }

    async fn unbind(
        binding_id: ServiceBindingId,
        instance_id: ServiceInstanceId,
    ) -> Result<(), Error> {
        let type_ = Lifecycle::get_type_for_binding_id(binding_id.clone()).await?;
        match Lifecycle::get_lifecycle(type_.clone())? {
            LifeycleType::Filesystem => filesystem_lifecycle::unbind(binding_id, instance_id).await,
            LifeycleType::Keyvalue => keyvalue_lifecycle::unbind(binding_id, instance_id).await,
        }
    }

    async fn list_bindings(instance_id: ServiceInstanceId) -> Result<Vec<ServiceBindingId>, Error> {
        let type_ = Lifecycle::get_type_for_instance_id(instance_id.clone()).await?;
        match Lifecycle::get_lifecycle(type_.clone())? {
            LifeycleType::Filesystem => filesystem_lifecycle::list_bindings(instance_id).await,
            LifeycleType::Keyvalue => keyvalue_lifecycle::list_bindings(instance_id).await,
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
    world: "lifecycle-router",
    generate_all
});

export!(Lifecycle);
