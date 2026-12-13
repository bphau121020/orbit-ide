use futures::FutureExt;
use http_client::{AsyncBody, BlockedHttpClient, HttpClient, Request};

#[test]
fn shared_client_denies_repeated_requests_without_transport() {
    let client = BlockedHttpClient::new();
    for uri in [
        "https://example.invalid",
        "http://127.0.0.1",
        "https://example.invalid",
    ] {
        let request = Request::get(uri).body(AsyncBody::empty()).unwrap();
        let Some(Err(error)) = client.send(request).now_or_never() else {
            panic!("expected immediate denial");
        };
        assert_eq!(
            error.downcast_ref::<std::io::Error>().unwrap().kind(),
            std::io::ErrorKind::PermissionDenied
        );
    }
}
