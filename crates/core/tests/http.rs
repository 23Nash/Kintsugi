//! The real HTTP client against a local socket serving one canned response.

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tracker_core::Error;
use tracker_core::sync::http::{Fetcher, HttpRequest, ReqwestFetcher};

#[tokio::test]
async fn sends_the_query_and_user_agent_and_returns_any_status_with_its_body() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut buf = vec![0u8; 4096];
        let n = socket.read(&mut buf).await.unwrap();
        let request = String::from_utf8_lossy(&buf[..n]).into_owned();
        let body = r#"{"status":"FAILED","comment":"Call limit exceeded"}"#;
        let response = format!(
            "HTTP/1.1 503 Service Unavailable\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        );
        socket.write_all(response.as_bytes()).await.unwrap();
        request
    });

    let fetcher = ReqwestFetcher::new().unwrap();
    let response = fetcher
        .get(&HttpRequest {
            url: format!("http://{addr}/api/user.status"),
            query: vec![("handle".into(), "a b".into()), ("from".into(), "1".into())],
        })
        .await
        .unwrap();

    let request = server.await.unwrap();
    assert!(
        request.starts_with("GET /api/user.status?handle=a+b&from=1 HTTP/1.1"),
        "{request}"
    );
    assert!(
        request
            .to_ascii_lowercase()
            .contains("user-agent: kintsugi/"),
        "{request}"
    );
    assert_eq!(response.status, 503);
    assert!(String::from_utf8_lossy(&response.body).contains("Call limit"));
}

#[tokio::test]
async fn a_refused_connection_is_a_network_error() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);

    let err = ReqwestFetcher::new()
        .unwrap()
        .get(&HttpRequest {
            url: format!("http://{addr}/"),
            query: Vec::new(),
        })
        .await
        .unwrap_err();

    assert!(matches!(err, Error::Network(_)), "{err:?}");
}
