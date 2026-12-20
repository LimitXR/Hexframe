//! Cliente de la API v2 con límite de 3 consultas/s y reintentos ante 429.
use crate::catalog::{Catalog, CatalogItem};
use crate::models::{ApiItem, ApiOrder, Envelope};
use crate::store::{Store, CATALOG, VERSIONS};
use governor::{DefaultDirectRateLimiter, Quota, RateLimiter};
use serde::{de::DeserializeOwned, Serialize};
use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::Duration;

pub const PROD_BASE_URL: &str = "https://api.warframe.market/v2";
const MAX_RETRIES: u32 = 3;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "kind", content = "detail")]
pub enum ApiError {
    Network(String),
    RateLimited,
    Unauthorized,
    Rejected(String),
    Status(u16),
    Parse(String),
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use crate::i18n::tr;
        match self {
            ApiError::Network(e) => write!(f, "{}: {e}", tr("sin conexión", "no connection")),
            ApiError::RateLimited => f.write_str(tr("demasiadas consultas, espera un momento", "too many requests, wait a moment")),
            ApiError::Unauthorized => f.write_str(tr(
                "tu sesión de warframe.market venció: volvé a iniciar sesión",
                "your warframe.market session expired: sign in again",
            )),
            ApiError::Rejected(r) => write!(f, "{}: {r}", tr("warframe.market rechazó el pedido", "warframe.market rejected the request")),
            ApiError::Status(c) => write!(f, "{} {c}", tr("el servidor respondió", "the server answered")),
            ApiError::Parse(e) => write!(f, "{}: {e}", tr("respuesta inesperada", "unexpected response")),
        }
    }
}

impl std::error::Error for ApiError {}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub enum CatalogSource {
    Fresh,
    Cache,
    CacheStale,
}

#[derive(Clone)]
pub struct ApiClient {
    base: String,
    http: reqwest::Client,
    limiter: Arc<DefaultDirectRateLimiter>,
    backoff: Duration,
}

impl ApiClient {
    pub fn new(base_url: &str) -> Self {
        Self::with_backoff(base_url, Duration::from_secs(1))
    }

    /// `backoff` es la primera espera ante 429; se duplica en cada reintento.
    pub fn with_backoff(base_url: &str, backoff: Duration) -> Self {
        let quota = Quota::per_second(NonZeroU32::new(3).unwrap()).allow_burst(NonZeroU32::new(1).unwrap());
        let http = reqwest::Client::builder()
            .user_agent(concat!("hexframe/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(15))
            .build()
            .expect("cliente HTTP");
        ApiClient {
            base: base_url.trim_end_matches('/').to_string(),
            http,
            limiter: Arc::new(RateLimiter::direct(quota)),
            backoff,
        }
    }

    async fn get<T: DeserializeOwned>(&self, path: &str, lang: Option<&str>) -> Result<T, ApiError> {
        self.send(reqwest::Method::GET, path, lang, None, None::<&()>).await
    }

    /// Pedido con reintentos ante 429. `token` va como `Authorization: Bearer`.
    pub(crate) async fn send<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        method: reqwest::Method,
        path: &str,
        lang: Option<&str>,
        token: Option<&str>,
        body: Option<&B>,
    ) -> Result<T, ApiError> {
        let mut wait = self.backoff;
        for attempt in 0..=MAX_RETRIES {
            self.limiter.until_ready().await;
            let mut req = self.http.request(method.clone(), format!("{}{}", self.base, path)).header("Platform", "pc");
            if let Some(l) = lang {
                req = req.header("Language", l);
            }
            if let Some(t) = token {
                req = req.bearer_auth(t);
            }
            if let Some(b) = body {
                req = req.json(b);
            }
            let resp = req.send().await.map_err(|e| ApiError::Network(e.to_string()))?;
            let status = resp.status().as_u16();
            if status == 429 {
                if attempt == MAX_RETRIES {
                    return Err(ApiError::RateLimited);
                }
                tokio::time::sleep(wait).await;
                wait *= 2;
                continue;
            }
            if status == 401 || (status == 403 && token.is_some() && path == "/me") {
                return Err(ApiError::Unauthorized);
            }
            if token.is_some() && (status == 400 || status == 403 || status == 409 || status == 422) {
                let text = resp.text().await.unwrap_or_default();
                return Err(ApiError::Rejected(rejection_reason(&text, status)));
            }
            if !resp.status().is_success() {
                return Err(ApiError::Status(status));
            }
            let bytes = resp.bytes().await.map_err(|e| ApiError::Network(e.to_string()))?;
            return serde_json::from_slice(&bytes).map_err(|e| ApiError::Parse(e.to_string()));
        }
        Err(ApiError::RateLimited)
    }

    pub async fn items(&self, lang: &str) -> Result<Vec<ApiItem>, ApiError> {
        Ok(self.get::<Envelope<Vec<ApiItem>>>("/items", Some(lang)).await?.data)
    }

    /// Detalle de un artículo (tax, ducados, partes del set), que `/items` no trae.
    pub async fn item(&self, slug: &str) -> Result<ApiItem, ApiError> {
        Ok(self.get::<Envelope<ApiItem>>(&format!("/item/{slug}"), None).await?.data)
    }

    pub async fn orders(&self, slug: &str) -> Result<Vec<ApiOrder>, ApiError> {
        Ok(self.get::<Envelope<Vec<ApiOrder>>>(&format!("/orders/item/{slug}"), None).await?.data)
    }

    pub async fn versions(&self) -> Result<serde_json::Value, ApiError> {
        self.get("/versions", None).await
    }
}

/// Motivo legible de un 400/403: el campo `error` de la respuesta si viene, si no el código.
fn rejection_reason(body: &str, status: u16) -> String {
    serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|v| v.get("error").cloned())
        .map(|e| match e {
            serde_json::Value::String(s) => s,
            other => other.to_string(),
        })
        .unwrap_or_else(|| format!("{} {status}", crate::i18n::tr("código", "code")))
}

/// Carga el catálogo: caché si `/versions` no cambió; descarga si cambió;
/// caché vieja si no hay red; error solo si no hay red ni caché.
pub async fn load_catalog(api: &ApiClient, store: &Store) -> Result<(Catalog, CatalogSource), ApiError> {
    let cached: Vec<CatalogItem> = store.load(CATALOG);
    let cached_versions: Option<serde_json::Value> = store.load(VERSIONS);
    let stale = |e: ApiError, cached: Vec<CatalogItem>| {
        if cached.is_empty() {
            Err(e)
        } else {
            Ok((Catalog::from_items(cached), CatalogSource::CacheStale))
        }
    };
    let versions = match api.versions().await {
        Ok(v) => v,
        Err(e) => return stale(e, cached),
    };
    if !cached.is_empty() && cached_versions.as_ref() == Some(&versions) {
        return Ok((Catalog::from_items(cached), CatalogSource::Cache));
    }
    // La lista en español ya trae `i18n.en` y `i18n.es`: alcanza con una descarga.
    match api.items("es").await {
        Ok(items) => {
            let catalog = Catalog::from_bilingual(items);
            // Si no se puede guardar, la app sigue funcionando con lo descargado.
            let _ = store.save(CATALOG, &catalog.items);
            let _ = store.save(VERSIONS, &versions);
            Ok((catalog, CatalogSource::Fresh))
        }
        Err(e) => stale(e, cached),
    }
}
