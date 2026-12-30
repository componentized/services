use std::fmt::Display;

use exports::componentized::services::credential_admin::{Credentials, Error, Guest, ServiceId};
use wasi::config::store as config;
use wasi::http::{
    client::send,
    types::{FieldName, Headers, Method, Request, Response, Scheme},
};

const HOST_KEY: &str = "host";
const SCHEME_KEY: &str = "scheme";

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

pub(crate) struct WebhookCredentialAdmin {}

impl WebhookCredentialAdmin {
    fn scheme() -> Result<Scheme, Error> {
        match config::get(SCHEME_KEY) {
            Ok(Some(scheme)) => match scheme.as_str() {
                "http" => Ok(Scheme::Http),
                "https" => Ok(Scheme::Https),
                other => Ok(Scheme::Other(other.to_string())),
            },
            Ok(None) => Ok(Scheme::Https),
            Err(e) => Err(Error::from(e.to_string()))?,
        }
    }
    fn host() -> Result<String, Error> {
        match config::get(HOST_KEY) {
            Ok(Some(host)) => Ok(host),
            Ok(None) => Err(Error::from("'host' config value is required")),
            Err(e) => Err(Error::from(e.to_string())),
        }
    }

    async fn make_request(path: &str, headers: Vec<(&str, &str)>) -> Result<Response, Error> {
        let request_headers = Headers::new();
        for (name, value) in headers {
            request_headers
                .set(&FieldName::from(name), &[value.as_bytes().to_vec()])
                .map_err(|e| Error::from(format!("invalid header '{name}': {e:?}")))?;
        }
        // no body, and no trailers once the writer is dropped
        let (_, trailers) = wit_future::new(|| Ok(None));
        let (request, _) = Request::new(request_headers, None, trailers, None);
        request
            .set_method(&Method::Post)
            .map_err(|_| Error::from("unable to set method"))?;
        request
            .set_scheme(Some(&Self::scheme()?))
            .map_err(|_| Error::from("unable to set scheme"))?;
        request
            .set_authority(Some(&Self::host()?))
            .map_err(|_| Error::from("unable to set authority"))?;
        request
            .set_path_with_query(Some(path))
            .map_err(|_| Error::from("unable to set path"))?;

        send(request)
            .await
            .map_err(|e| Error::from(format!("http error: {e:?}")))
    }
}

impl Guest for WebhookCredentialAdmin {
    async fn publish(id: ServiceId, credentials: Credentials) -> Result<(), Error> {
        check_id(&id)?;

        let service_credentials = serde_json::to_string(&credentials).unwrap();

        let response = Self::make_request(
            "/services/credentials/publish",
            vec![
                ("service-id", &id.to_string()),
                ("service-credentials", &service_credentials),
            ],
        )
        .await?;
        match response.get_status_code() {
            204 => Ok(()),
            code => Err(Error::from(format!("unexpected http status {code}"))),
        }
    }

    async fn destroy(id: ServiceId) -> Result<(), Error> {
        check_id(&id)?;

        let response = Self::make_request(
            "/services/credentials/destroy",
            vec![("service-id", &id.to_string())],
        )
        .await?;
        match response.get_status_code() {
            204 => Ok(()),
            code => Err(Error::from(format!("unexpected http status {code}"))),
        }
    }
}

impl Display for ServiceId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Instance(id) => f.write_str(&id),
            Self::Binding(id) => f.write_str(&id),
        }
    }
}

wit_bindgen::generate!({
    path: "../wit",
    world: "webhook-credential-admin",
    features: ["clocks-timezone"],
    generate_all
});

export!(WebhookCredentialAdmin);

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
