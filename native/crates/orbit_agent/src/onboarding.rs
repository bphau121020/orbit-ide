use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const INVALID_KEY: &str = "Invalid API key format";
const STORE_ERROR: &str = "Credential store unavailable";
#[cfg(any(windows, test))]
const MISSING_KEY: &str = "API key not configured";
const MAX_KEY_BYTES: usize = 1024;
static MUTATIONS: Mutex<()> = Mutex::new(());

#[derive(Clone, Copy)]
enum Provider {
    Groq,
    OpenRouter,
}

impl Provider {
    fn parse(name: &str) -> Result<Self, &'static str> {
        match name {
            "groq" => Ok(Self::Groq),
            "openrouter" => Ok(Self::OpenRouter),
            _ => Err("Unsupported provider"),
        }
    }
}

fn validate_key(key: &str) -> Result<(), &'static str> {
    let token = key.trim_end_matches('=');
    if key.len() > MAX_KEY_BYTES
        || token.is_empty()
        || !token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-._~+/".contains(&b))
    {
        return Err(INVALID_KEY);
    }
    Ok(())
}

pub struct ProviderManager {
    path: PathBuf,
    #[cfg(test)]
    fixture: Option<Mutex<std::collections::BTreeMap<String, String>>>,
}

impl ProviderManager {
    pub fn new(path: &Path) -> Self {
        Self {
            path: path.to_owned(),
            #[cfg(test)]
            fixture: None,
        }
    }

    #[cfg(test)]
    pub(crate) fn fixture() -> Self {
        Self {
            path: PathBuf::new(),
            fixture: Some(Mutex::default()),
        }
    }

    fn target(&self, name: &str) -> Result<String, &'static str> {
        Provider::parse(name)?;
        #[cfg(test)]
        if self.fixture.is_some() {
            return Ok(format!("fixture:{name}:api-key"));
        }
        #[cfg(windows)]
        {
            let reference =
                crate::providers::credential_reference(&self.path, name).ok_or(STORE_ERROR)?;
            Ok(format!("{reference}:api-key"))
        }
        #[cfg(not(windows))]
        Err(STORE_ERROR)
    }

    fn load(&self, target: &str) -> Result<Option<String>, &'static str> {
        #[cfg(test)]
        if let Some(keys) = &self.fixture {
            return Ok(keys.lock().map_err(|_| STORE_ERROR)?.get(target).cloned());
        }
        #[cfg(windows)]
        {
            credentials::read(target)
        }
        #[cfg(not(windows))]
        {
            let _ = target;
            Err(STORE_ERROR)
        }
    }

    pub fn configured(&self, name: &str) -> Result<bool, &'static str> {
        Ok(self.load(&self.target(name)?)?.is_some())
    }

    pub fn save(&self, name: &str, key: &str, replace: bool) -> Result<(), &'static str> {
        let target = self.target(name)?;
        validate_key(key)?;
        let _guard = MUTATIONS.lock().map_err(|_| STORE_ERROR)?;
        match (replace, self.load(&target)?.is_some()) {
            (false, true) => return Err("API key already configured"),
            (true, false) => return Err(MISSING_KEY),
            _ => {}
        }
        #[cfg(test)]
        if let Some(keys) = &self.fixture {
            keys.lock()
                .map_err(|_| STORE_ERROR)?
                .insert(target, key.to_owned());
            return Ok(());
        }
        #[cfg(windows)]
        {
            credentials::write(&target, key)
        }
        #[cfg(not(windows))]
        Err(STORE_ERROR)
    }

    pub fn remove(&self, name: &str) -> Result<(), &'static str> {
        let target = self.target(name)?;
        let _guard = MUTATIONS.lock().map_err(|_| STORE_ERROR)?;
        #[cfg(test)]
        if let Some(keys) = &self.fixture {
            return keys
                .lock()
                .map_err(|_| STORE_ERROR)?
                .remove(&target)
                .map(|_| ())
                .ok_or(MISSING_KEY);
        }
        #[cfg(windows)]
        {
            credentials::remove(&target)
        }
        #[cfg(not(windows))]
        {
            let _ = target;
            Err(STORE_ERROR)
        }
    }

    pub fn discover(&self, name: &str) -> Result<Value, &'static str> {
        let provider = Provider::parse(name)?;
        #[cfg(test)]
        if self.fixture.is_some() {
            let key = self.load(&self.target(name)?)?.ok_or(MISSING_KEY)?;
            return discovery::fetch(provider, &key, &discovery::FixtureClient);
        }
        let key = read_key(&self.path, name).ok_or("API key unavailable")?;
        #[cfg(windows)]
        {
            let client = reqwest_client::ReqwestClient::user_agent("Orbit")
                .map_err(|_| "Discovery client unavailable")?;
            discovery::fetch(provider, &key, &client)
        }
        #[cfg(not(windows))]
        {
            let _ = (provider, key);
            Err(STORE_ERROR)
        }
    }
}

pub(crate) fn read_key(path: &Path, name: &str) -> Option<String> {
    let manager = ProviderManager::new(path);
    manager.load(&manager.target(name).ok()?).ok()?
}

#[cfg(windows)]
mod credentials {
    use super::{MISSING_KEY, STORE_ERROR, validate_key};
    use windows::Win32::Foundation::ERROR_NOT_FOUND;
    use windows::Win32::Security::Credentials::{
        CRED_MAX_CREDENTIAL_BLOB_SIZE, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW,
        CredDeleteW, CredFree, CredReadW, CredWriteW,
    };
    use windows::core::{PCWSTR, PWSTR};

    struct Credential(std::ptr::NonNull<CREDENTIALW>);

    impl Drop for Credential {
        fn drop(&mut self) {
            unsafe { CredFree(self.0.as_ptr().cast()) };
        }
    }

    pub(super) fn read(target: &str) -> Result<Option<String>, &'static str> {
        let name: Vec<u16> = target.encode_utf16().chain([0]).collect();
        let mut raw = std::ptr::null_mut();
        let result = unsafe {
            CredReadW(
                PCWSTR::from_raw(name.as_ptr()),
                CRED_TYPE_GENERIC,
                None,
                &mut raw,
            )
        };
        if let Err(error) = result {
            return if error.code() == ERROR_NOT_FOUND.to_hresult() {
                Ok(None)
            } else {
                Err(STORE_ERROR)
            };
        }
        let credential = Credential(std::ptr::NonNull::new(raw).ok_or(STORE_ERROR)?);
        let entry = unsafe { credential.0.as_ref() };
        let size = entry.CredentialBlobSize;
        if size == 0 || size > CRED_MAX_CREDENTIAL_BLOB_SIZE || entry.CredentialBlob.is_null() {
            return Err(STORE_ERROR);
        }
        let bytes = unsafe { std::slice::from_raw_parts(entry.CredentialBlob, size as usize) };
        let key = std::str::from_utf8(bytes).map_err(|_| STORE_ERROR)?;
        validate_key(key)?;
        Ok(Some(key.to_owned()))
    }

    pub(super) fn write(target: &str, key: &str) -> Result<(), &'static str> {
        let mut name: Vec<u16> = target.encode_utf16().chain([0]).collect();
        let credential = CREDENTIALW {
            Type: CRED_TYPE_GENERIC,
            TargetName: PWSTR::from_raw(name.as_mut_ptr()),
            CredentialBlobSize: key.len() as u32,
            CredentialBlob: key.as_ptr().cast_mut(),
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            ..CREDENTIALW::default()
        };
        unsafe { CredWriteW(&credential, 0) }.map_err(|_| STORE_ERROR)
    }

    pub(super) fn remove(target: &str) -> Result<(), &'static str> {
        let name: Vec<u16> = target.encode_utf16().chain([0]).collect();
        unsafe { CredDeleteW(PCWSTR::from_raw(name.as_ptr()), CRED_TYPE_GENERIC, None) }.map_err(
            |error| {
                if error.code() == ERROR_NOT_FOUND.to_hresult() {
                    MISSING_KEY
                } else {
                    STORE_ERROR
                }
            },
        )
    }
}

#[cfg(any(windows, test))]
mod discovery {
    use super::{INVALID_KEY, Provider, validate_key};
    use futures::AsyncReadExt;
    use http_client::{
        AsyncBody, HttpClient, RedirectPolicy, Request, RequestTimeout, Response, StatusCode,
        http::{HeaderValue, header},
    };
    use serde_json::{Value, json};
    use std::collections::BTreeSet;
    use std::time::Duration;

    const GROQ: &str = "https://api.groq.com/openai/v1/models";
    const OPENROUTER: &str = "https://openrouter.ai/api/v1/models";
    const TIMEOUT: Duration = Duration::from_secs(15);
    const MAX_BYTES: usize = 4 * 1024 * 1024;
    const MAX_MODELS: usize = 2048;
    const INVALID_RESPONSE: &str = "Invalid model catalog";
    const REQUEST_FAILED: &str = "Model discovery failed";

    pub(super) fn fetch(
        provider: Provider,
        key: &str,
        client: &dyn HttpClient,
    ) -> Result<Value, &'static str> {
        validate_key(key)?;
        let endpoint = match provider {
            Provider::Groq => GROQ,
            Provider::OpenRouter => OPENROUTER,
        };
        let mut bearer =
            HeaderValue::from_str(&format!("Bearer {key}")).map_err(|_| INVALID_KEY)?;
        bearer.set_sensitive(true);
        let request = Request::get(endpoint)
            .header(header::AUTHORIZATION, bearer)
            .header(header::ACCEPT, "application/json")
            .extension(RedirectPolicy::NoFollow)
            .extension(RequestTimeout(TIMEOUT))
            .body(AsyncBody::empty())
            .map_err(|_| REQUEST_FAILED)?;
        smol::block_on(async {
            let response = client.send(request).await.map_err(|_| REQUEST_FAILED)?;
            read_response(provider, key, response).await
        })
    }

    async fn read_response(
        provider: Provider,
        key: &str,
        response: Response<AsyncBody>,
    ) -> Result<Value, &'static str> {
        match response.status() {
            StatusCode::OK => {}
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
                return Err("Provider denied access");
            }
            StatusCode::TOO_MANY_REQUESTS => return Err("Provider rate limited"),
            _ => return Err(REQUEST_FAILED),
        }
        let content_type = response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split(';').next())
            .ok_or(INVALID_RESPONSE)?;
        if !content_type.trim().eq_ignore_ascii_case("application/json") {
            return Err(INVALID_RESPONSE);
        }
        let mut bytes = Vec::new();
        response
            .into_body()
            .take(MAX_BYTES as u64 + 1)
            .read_to_end(&mut bytes)
            .await
            .map_err(|_| REQUEST_FAILED)?;
        if bytes.len() > MAX_BYTES {
            return Err(INVALID_RESPONSE);
        }
        let catalog: Value = serde_json::from_slice(&bytes).map_err(|_| INVALID_RESPONSE)?;
        project_models(provider, key, &catalog)
    }

    fn project_models(
        provider: Provider,
        key: &str,
        catalog: &Value,
    ) -> Result<Value, &'static str> {
        let data = catalog["data"].as_array().ok_or(INVALID_RESPONSE)?;
        if catalog.get("error").is_some() || data.len() > MAX_MODELS {
            return Err(INVALID_RESPONSE);
        }
        let mut seen = BTreeSet::new();
        let mut models = Vec::with_capacity(data.len());
        for item in data {
            let id = item["id"].as_str().ok_or(INVALID_RESPONSE)?;
            if id.len() > 128
                || !id.starts_with(|c: char| c.is_ascii_alphanumeric())
                || !id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-/:".contains(&b))
                || id.split('/').any(|part| matches!(part, "" | "." | ".."))
                || id.contains(key)
                || id.contains("gsk_")
                || id.contains("sk-or-")
                || !seen.insert(id)
            {
                return Err(INVALID_RESPONSE);
            }
            let (context, active) = match provider {
                Provider::Groq => (&item["context_window"], &item["active"]),
                Provider::OpenRouter => (&item["context_length"], &Value::Null),
            };
            let context_limit = match context {
                Value::Null => None,
                value => Some(
                    value
                        .as_u64()
                        .filter(|n| (1..=u32::MAX as u64).contains(n))
                        .ok_or(INVALID_RESPONSE)?,
                ),
            };
            if !active.is_null() && !active.is_boolean() {
                return Err(INVALID_RESPONSE);
            }
            models.push(json!({"id": id, "context_limit": context_limit, "active": active}));
        }
        Ok(json!({"models": models}))
    }

    #[cfg(test)]
    pub(super) struct FixtureClient;

    #[cfg(test)]
    impl HttpClient for FixtureClient {
        fn user_agent(&self) -> Option<&HeaderValue> {
            None
        }

        fn proxy(&self) -> Option<&http_client::Url> {
            None
        }

        fn send(
            &self,
            request: Request<AsyncBody>,
        ) -> futures::future::BoxFuture<'static, anyhow::Result<Response<AsyncBody>>> {
            Box::pin(async move {
                let auth = request.headers().get(header::AUTHORIZATION);
                anyhow::ensure!(
                    request.method() == http_client::Method::GET
                        && matches!(request.body().0, http_client::Inner::Empty)
                        && auth.is_some_and(|value| {
                            value.is_sensitive() && value.as_bytes().starts_with(b"Bearer ")
                        })
                        && request.extensions().get::<RedirectPolicy>()
                            == Some(&RedirectPolicy::NoFollow)
                        && request.extensions().get::<RequestTimeout>()
                            == Some(&RequestTimeout(TIMEOUT)),
                    "Unexpected fixture request"
                );
                let body = match request.uri().to_string().as_str() {
                    "https://api.groq.com/openai/v1/models" => json!({"data": [{
                        "id": "fixture/groq-model", "context_window": 8192, "active": true
                    }]}),
                    "https://openrouter.ai/api/v1/models" => json!({"data": [{
                        "id": "fixture/openrouter-model", "context_length": 16384
                    }]}),
                    _ => anyhow::bail!("Unexpected fixture destination"),
                };
                Ok(Response::builder()
                    .header(header::CONTENT_TYPE, "application/json; charset=utf-8")
                    .body(AsyncBody::from(body.to_string()))?)
            })
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn response(status: u16, mime: &str, body: String) -> Result<Value, &'static str> {
            let response = Response::builder()
                .status(status)
                .header(header::CONTENT_TYPE, mime)
                .body(AsyncBody::from(body))
                .unwrap();
            smol::block_on(read_response(Provider::Groq, "synthetic-token", response))
        }

        #[test]
        fn rejects_redirects_http_errors_and_invalid_bodies_without_echoing_them() {
            for status in [201, 204, 301, 302, 307, 308, 401, 403, 429, 500] {
                let result = response(status, "application/json", "synthetic-token".into());
                assert!(!result.unwrap_err().contains("synthetic-token"));
            }
            let valid = r#"{"data":[]}"#;
            assert!(response(200, "text/html", valid.into()).is_err());
            assert!(response(200, "application/json", "{".into()).is_err());
            let oversized = format!("{valid}{}", " ".repeat(MAX_BYTES));
            assert!(response(200, "application/json", oversized).is_err());
            assert_eq!(
                response(200, "application/json", valid.into()),
                Ok(json!({"models": []}))
            );
        }

        #[test]
        fn refuses_invalid_or_reflected_model_metadata() {
            for catalog in [
                json!({}),
                json!({"data": [], "error": "synthetic-token"}),
                json!({"data": [{}]}),
                json!({"data": [{"id": 42}]}),
                json!({"data": [{"id": "valid"}, {"id": "valid"}]}),
                json!({"data": [{"id": "a/../b"}]}),
                json!({"data": [{"id": "<script>"}]}),
                json!({"data": [{"id": "model/synthetic-token"}]}),
                json!({"data": [{"id": "a", "context_window": -1}]}),
                json!({"data": [{"id": "a", "context_window": "4096"}]}),
                json!({"data": [{"id": "a", "active": 1}]}),
                json!({"data": vec![Value::Null; MAX_MODELS + 1]}),
            ] {
                assert_eq!(
                    project_models(Provider::Groq, "synthetic-token", &catalog),
                    Err(INVALID_RESPONSE)
                );
            }
        }

        #[test]
        fn catalog_is_not_a_grant_or_proof_of_free_quota() {
            let catalog = json!({"data": [{
                "id": "example/demo:free",
                "description": "synthetic-token",
                "active": true,
                "verified_free": true,
                "remaining_tokens": 99999,
                "context_window": 2048
            }]});
            assert_eq!(
                project_models(Provider::OpenRouter, "synthetic-token", &catalog),
                Ok(json!({"models": [{
                    "id": "example/demo:free", "context_limit": null, "active": null
                }]}))
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[cfg(windows)]
    #[test]
    fn isolated_windows_credential_roundtrip() {
        if std::env::var("ORBIT_TEST_WINDOWS_VAULT").as_deref() != Ok("1") {
            return;
        }
        use windows::Win32::Security::Cryptography::{
            BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom,
        };
        let mut id = [0; 16];
        unsafe { BCryptGenRandom(None, &mut id, BCRYPT_USE_SYSTEM_PREFERRED_RNG) }
            .ok()
            .unwrap();
        let target = orbit_core::credential_namespace(
            "groq:api-key",
            &format!("orbit-qa-{:032x}", u128::from_le_bytes(id)),
        );
        assert!(credentials::read(&target).unwrap().is_none());
        credentials::write(&target, "synthetic-first").unwrap();
        let first = credentials::read(&target);
        let update = credentials::write(&target, "synthetic-replacement");
        let second = credentials::read(&target);
        credentials::remove(&target).unwrap();
        assert!(credentials::read(&target).unwrap().is_none());
        assert!(first.unwrap().as_deref() == Some("synthetic-first"));
        update.unwrap();
        assert!(second.unwrap().as_deref() == Some("synthetic-replacement"));
    }

    #[test]
    fn credential_lifecycle_is_isolated_and_requires_explicit_replacement() {
        let manager = ProviderManager::fixture();
        assert_eq!(manager.configured("groq"), Ok(false));
        assert_eq!(
            manager.save("groq", "synthetic-first", true),
            Err(MISSING_KEY)
        );
        assert!(manager.discover("groq").is_err());
        manager.save("groq", "synthetic-first", false).unwrap();
        assert_eq!(manager.configured("groq"), Ok(true));
        assert_eq!(manager.configured("openrouter"), Ok(false));
        assert_eq!(ProviderManager::fixture().configured("groq"), Ok(false));
        assert!(manager.save("groq", "synthetic-next", false).is_err());
        let target = manager.target("groq").unwrap();
        assert!(target.ends_with(":api-key"));
        assert!(manager.load(&target).unwrap().as_deref() == Some("synthetic-first"));
        manager.save("groq", "synthetic-next", true).unwrap();
        assert!(manager.load(&target).unwrap().as_deref() == Some("synthetic-next"));
        manager
            .save("openrouter", "synthetic-other", false)
            .unwrap();
        manager.remove("groq").unwrap();
        assert_eq!(manager.configured("groq"), Ok(false));
        assert!(manager.remove("groq").is_err());
        assert!(manager.discover("groq").is_err());
        assert_eq!(manager.configured("openrouter"), Ok(true));
    }

    #[test]
    fn invalid_input_cannot_mutate_the_store_or_choose_a_destination() {
        let manager = ProviderManager::fixture();
        for name in [
            "",
            "Groq",
            "groq ",
            "groq\0",
            "https://api.groq.com",
            "other",
        ] {
            assert!(manager.configured(name).is_err());
            assert!(manager.save(name, "synthetic-token", false).is_err());
            assert!(manager.remove(name).is_err());
            assert!(manager.discover(name).is_err());
        }
        for key in [
            "",
            " ",
            " key",
            "key ",
            "one\0two",
            "key\r\nHost: bad",
            "é",
            "{}",
            "==",
            "a=b",
        ] {
            assert_eq!(manager.save("groq", key, false), Err(INVALID_KEY));
        }
        let oversized = "x".repeat(MAX_KEY_BYTES + 1);
        assert_eq!(manager.save("groq", &oversized, true), Err(INVALID_KEY));
        assert_eq!(manager.configured("groq"), Ok(false));
    }

    #[test]
    fn discovery_uses_the_provider_specific_get_contract() {
        let manager = ProviderManager::fixture();
        for (name, expected) in [
            (
                "groq",
                json!({"id": "fixture/groq-model", "context_limit": 8192, "active": true}),
            ),
            (
                "openrouter",
                json!({"id": "fixture/openrouter-model", "context_limit": 16384, "active": null}),
            ),
        ] {
            manager.save(name, "synthetic-token", false).unwrap();
            assert_eq!(manager.discover(name), Ok(json!({"models": [expected]})));
        }
    }

    #[cfg(not(windows))]
    #[test]
    fn production_store_fails_closed_without_windows() {
        let path = Path::new(".");
        let manager = ProviderManager::new(path);
        assert!(manager.configured("groq").is_err());
        assert!(manager.save("groq", "synthetic-token", false).is_err());
        assert!(manager.remove("groq").is_err());
        assert!(manager.discover("groq").is_err());
        assert!(read_key(path, "groq").is_none());
    }
}
