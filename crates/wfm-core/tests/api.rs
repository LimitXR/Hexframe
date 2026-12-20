use std::time::{Duration, Instant};
use wfm_core::api::*;
use wfm_core::store::{Store, CATALOG, VERSIONS};
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const ITEMS: &str = include_str!("fixtures/items_bilingual.json");
const ITEMS_EN: &str = include_str!("fixtures/items_en.json");
const ORDERS: &str = include_str!("fixtures/orders_mod.json");

fn client(s: &MockServer) -> ApiClient {
    ApiClient::with_backoff(&s.uri(), Duration::from_millis(10))
}

fn json(body: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_raw(body.to_string(), "application/json")
}

async fn mount_items(s: &MockServer) {
    // Una sola descarga en español: trae nombres en inglés y en español.
    Mock::given(method("GET")).and(path("/items")).and(header("Language", "es")).respond_with(json(ITEMS)).expect(1).mount(s).await;
}

#[tokio::test]
async fn sends_platform_header() {
    let s = MockServer::start().await;
    Mock::given(method("GET")).and(path("/orders/item/primed_continuity")).and(header("Platform", "pc"))
        .respond_with(json(ORDERS)).expect(1).mount(&s).await;
    let orders = client(&s).orders("primed_continuity").await.unwrap();
    assert_eq!(orders.len(), 4);
}

#[tokio::test]
async fn retries_on_429_then_succeeds() {
    let s = MockServer::start().await;
    Mock::given(path("/orders/item/x")).respond_with(ResponseTemplate::new(429)).up_to_n_times(2).mount(&s).await;
    Mock::given(path("/orders/item/x")).respond_with(json(ORDERS)).mount(&s).await;
    assert!(client(&s).orders("x").await.is_ok());
    assert_eq!(s.received_requests().await.unwrap().len(), 3);
}

#[tokio::test]
async fn gives_up_after_three_retries() {
    let s = MockServer::start().await;
    Mock::given(path("/orders/item/x")).respond_with(ResponseTemplate::new(429)).mount(&s).await;
    assert!(matches!(client(&s).orders("x").await, Err(ApiError::RateLimited)));
    assert_eq!(s.received_requests().await.unwrap().len(), 4);
}

#[tokio::test]
async fn server_error_is_status() {
    let s = MockServer::start().await;
    Mock::given(path("/orders/item/x")).respond_with(ResponseTemplate::new(500)).mount(&s).await;
    assert!(matches!(client(&s).orders("x").await, Err(ApiError::Status(500))));
}

#[tokio::test]
async fn rate_limited_to_3_per_second() {
    let s = MockServer::start().await;
    Mock::given(path("/orders/item/x")).respond_with(json(ORDERS)).mount(&s).await;
    let c = client(&s);
    let t = Instant::now();
    for _ in 0..7 {
        c.orders("x").await.unwrap();
    }
    assert!(t.elapsed() >= Duration::from_millis(1900), "{:?}", t.elapsed());
}

#[tokio::test]
async fn catalog_fresh_then_cached_when_versions_unchanged() {
    let s = MockServer::start().await;
    Mock::given(path("/versions")).respond_with(json(r#"{"data":{"id":"v1"}}"#)).mount(&s).await;
    mount_items(&s).await;
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path());
    let c = client(&s);
    let (cat, src) = load_catalog(&c, &store).await.unwrap();
    assert_eq!(src, CatalogSource::Fresh);
    assert_eq!(cat.get("primed_continuity").unwrap().name_es.as_deref(), Some("Continuidad Primaria"));
    assert!(dir.path().join(CATALOG).exists() && dir.path().join(VERSIONS).exists());
    s.reset().await;
    Mock::given(path("/versions")).respond_with(json(r#"{"data":{"id":"v1"}}"#)).mount(&s).await;
    Mock::given(path("/items")).respond_with(json(ITEMS_EN)).expect(0).mount(&s).await;
    let (cat, src) = load_catalog(&c, &store).await.unwrap();
    assert_eq!(src, CatalogSource::Cache);
    assert!(cat.get("fusion_core").is_some(), "índices rearmados desde la caché");
}

#[tokio::test]
async fn catalog_refetches_when_versions_change() {
    let s = MockServer::start().await;
    Mock::given(path("/versions")).respond_with(json(r#"{"data":{"id":"v2"}}"#)).mount(&s).await;
    mount_items(&s).await;
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path());
    store.save(VERSIONS, &serde_json::json!({"data":{"id":"v1"}})).unwrap();
    let (_, src) = load_catalog(&client(&s), &store).await.unwrap();
    assert_eq!(src, CatalogSource::Fresh);
}

#[tokio::test]
async fn catalog_falls_back_to_cache_when_offline() {
    let s = MockServer::start().await;
    Mock::given(path("/versions")).respond_with(json(r#"{"data":{"id":"v1"}}"#)).mount(&s).await;
    mount_items(&s).await;
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path());
    load_catalog(&client(&s), &store).await.unwrap();
    s.reset().await;
    Mock::given(path("/versions")).respond_with(ResponseTemplate::new(500)).mount(&s).await;
    let (cat, src) = load_catalog(&client(&s), &store).await.unwrap();
    assert_eq!(src, CatalogSource::CacheStale);
    assert!(cat.get("primed_continuity").is_some());
}

#[tokio::test]
async fn catalog_errors_without_cache_and_network() {
    let s = MockServer::start().await;
    Mock::given(path("/versions")).respond_with(ResponseTemplate::new(500)).mount(&s).await;
    let dir = tempfile::tempdir().unwrap();
    assert!(load_catalog(&client(&s), &Store::new(dir.path())).await.is_err());
}

#[tokio::test]
async fn fetches_item_detail() {
    let s = MockServer::start().await;
    Mock::given(method("GET")).and(path("/item/rhino_prime_set")).and(header("Platform", "pc"))
        .respond_with(json(include_str!("fixtures/item_detail_set.json"))).mount(&s).await;
    let d = client(&s).item("rhino_prime_set").await.unwrap();
    assert_eq!(d.set_parts.len(), 5);
}
