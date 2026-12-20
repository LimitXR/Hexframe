use std::time::Duration;
use wfm_core::account::*;
use wfm_core::api::{ApiClient, ApiError};
use wfm_core::models::OrderType;
use wiremock::matchers::{body_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn client(s: &MockServer) -> ApiClient {
    ApiClient::with_backoff(&s.uri(), Duration::from_millis(10))
}

fn json(code: u16, body: serde_json::Value) -> ResponseTemplate {
    ResponseTemplate::new(code).set_body_json(body)
}

fn order_json(id: &str, plat: u32, qty: u32) -> serde_json::Value {
    serde_json::json!({"id": id, "type": "sell", "platinum": plat, "quantity": qty, "visible": true,
        "itemId": "item1", "rank": 0, "createdAt": "2026-12-20T00:00:00Z", "updatedAt": "2026-12-20T00:00:00Z"})
}

#[tokio::test]
async fn me_sends_bearer_token() {
    let s = MockServer::start().await;
    Mock::given(method("GET")).and(path("/me")).and(header("Authorization", "Bearer tok"))
        .respond_with(json(200, serde_json::json!({"data": {"id": "u1", "ingameName": "LimitXR", "slug": "limitxr", "avatar": null}})))
        .expect(1).mount(&s).await;
    let me = client(&s).me("tok").await.unwrap();
    assert_eq!(me.ingame_name, "LimitXR");
}

#[tokio::test]
async fn unauthorized_is_its_own_error() {
    let s = MockServer::start().await;
    Mock::given(path("/me")).respond_with(ResponseTemplate::new(401)).mount(&s).await;
    assert_eq!(client(&s).me("bad").await.unwrap_err(), ApiError::Unauthorized);
}

#[tokio::test]
async fn my_orders_parse() {
    let s = MockServer::start().await;
    Mock::given(method("GET")).and(path("/orders/my")).and(header("Authorization", "Bearer tok"))
        .respond_with(json(200, serde_json::json!({"data": [order_json("o1", 50, 2)]}))).mount(&s).await;
    let orders = client(&s).my_orders("tok").await.unwrap();
    assert_eq!(orders.len(), 1);
    assert_eq!((orders[0].platinum, orders[0].quantity, orders[0].visible), (50, 2, true));
    assert_eq!(orders[0].item_id, "item1");
}

#[tokio::test]
async fn create_order_posts_camel_case_without_empty_fields() {
    let s = MockServer::start().await;
    Mock::given(method("POST")).and(path("/order"))
        .and(body_json(serde_json::json!({"itemId": "item1", "type": "sell", "platinum": 40, "quantity": 1, "visible": true})))
        .respond_with(json(201, serde_json::json!({"data": order_json("o9", 40, 1)}))).expect(1).mount(&s).await;
    let o = NewOrder { item_id: "item1".into(), r#type: OrderType::Sell, platinum: 40, quantity: 1, visible: true, rank: None };
    assert_eq!(client(&s).create_order("tok", &o).await.unwrap().id, "o9");
}

#[tokio::test]
async fn update_close_and_delete_order() {
    let s = MockServer::start().await;
    Mock::given(method("PATCH")).and(path("/order/o1")).and(body_json(serde_json::json!({"platinum": 45})))
        .respond_with(json(200, serde_json::json!({"data": order_json("o1", 45, 2)}))).expect(1).mount(&s).await;
    Mock::given(method("POST")).and(path("/order/o1/close")).and(body_json(serde_json::json!({"quantity": 1})))
        .respond_with(json(200, serde_json::json!({"data": {"id": "t1"}}))).expect(1).mount(&s).await;
    Mock::given(method("DELETE")).and(path("/order/o1"))
        .respond_with(json(200, serde_json::json!({"data": order_json("o1", 45, 2)}))).expect(1).mount(&s).await;
    let c = client(&s);
    let patch = OrderPatch { platinum: Some(45), ..Default::default() };
    assert_eq!(c.update_order("tok", "o1", &patch).await.unwrap().platinum, 45);
    c.close_order("tok", "o1", 1).await.unwrap();
    c.delete_order("tok", "o1").await.unwrap();
}

const JWT: &str = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJ1MSJ9.c2lnbmF0dXJlX2hlcmU";

#[test]
fn token_candidates_prefer_jwt_cookie_and_strip_prefix() {
    let cookies = vec![
        ("_ga".to_string(), "GA1.1.123".to_string()),
        ("other".to_string(), format!("{JWT}x")),
        ("JWT".to_string(), format!("JWT {JWT}")),
    ];
    // Solo la cookie de sesión: nunca se mandan a la API tokens de otras cookies (publicidad, etc.).
    assert_eq!(token_candidates(&cookies), vec![JWT.to_string()]);
}

#[test]
fn token_candidates_decode_url_encoded_and_quoted_values() {
    let cookies = vec![("JWT".to_string(), format!("%22{JWT}%22"))];
    assert_eq!(token_candidates(&cookies), vec![JWT.to_string()]);
}
