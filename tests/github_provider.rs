use github_local_indexer::adapters::github::GitHubProvider;
use github_local_indexer::application::ports::GithubProvider;
use github_local_indexer::domain::source::Source;
use wiremock::matchers::{method, path_regex};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn github_provider_fetches_issues_and_pull_requests() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path_regex(r"/repos/acme/demo/issues"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([
            {
                "number": 7,
                "title": "Bug",
                "body": "details",
                "updated_at": "2026-01-01T00:00:00Z",
                "html_url": "https://github.com/acme/demo/issues/7"
            }
        ])))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path_regex(r"^/repos/acme/demo/pulls$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([
            {
                "number": 8,
                "title": "Feature PR",
                "body": "adds feature",
                "updated_at": "2026-02-01T00:00:00Z",
                "html_url": "https://github.com/acme/demo/pull/8"
            }
        ])))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path_regex(r"/repos/acme/demo/pulls/8/reviews"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([
            {
                "id": 99,
                "body": "Looks good",
                "state": "APPROVED",
                "submitted_at": "2026-02-01T01:00:00Z",
                "html_url": "https://github.com/acme/demo/pull/8#review-99"
            }
        ])))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path_regex(r"/repos/acme/demo/pulls/8/comments"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([
            {
                "id": 100,
                "body": "nit: rename variable",
                "path": "src/main.rs",
                "line": 12,
                "updated_at": "2026-02-01T02:00:00Z",
                "html_url": "https://github.com/acme/demo/pull/8#discussion-100"
            }
        ])))
        .mount(&server)
        .await;

    let provider = GitHubProvider::with_api_base(server.uri());
    let source = Source::new("acme".into(), "demo".into());

    let issues = provider.fetch_issues(&source, None).await.unwrap();
    assert_eq!(issues.len(), 1);

    let prs = provider.fetch_pull_requests(&source, None).await.unwrap();
    assert_eq!(prs.len(), 1);

    let reviews = provider
        .fetch_pull_request_reviews(&source, "8")
        .await
        .unwrap();
    assert_eq!(reviews.len(), 1);

    let inline = provider
        .fetch_pull_request_review_comments(&source, "8")
        .await
        .unwrap();
    assert_eq!(inline.len(), 1);
}

#[tokio::test]
async fn pulls_incremental_paginates_by_updated_and_stops_at_cutoff() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path_regex(r"^/repos/acme/demo/pulls$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([
            {
                "number": 20,
                "title": "New PR",
                "body": "recent",
                "updated_at": "2026-03-01T12:00:00Z",
                "html_url": "https://github.com/acme/demo/pull/20"
            },
            {
                "number": 10,
                "title": "Old PR",
                "body": "stale",
                "updated_at": "2026-01-01T00:00:00Z",
                "html_url": "https://github.com/acme/demo/pull/10"
            }
        ])))
        .mount(&server)
        .await;

    let provider = GitHubProvider::with_api_base(server.uri());
    let source = Source::new("acme".into(), "demo".into());

    let all = provider.fetch_pull_requests(&source, None).await.unwrap();
    assert_eq!(all.len(), 2);

    let incremental = provider
        .fetch_pull_requests(&source, Some("2026-02-01T00:00:00Z"))
        .await
        .unwrap();
    assert_eq!(incremental.len(), 1);
    assert_eq!(incremental[0].remote_id, "20");
}

use github_local_indexer::domain::error::AppError;

async fn issues_error(status: u16) -> AppError {
    issues_error_with_headers(status, &[]).await
}

async fn issues_error_with_headers(status: u16, headers: &[(&str, &str)]) -> AppError {
    let server = MockServer::start().await;
    let mut template =
        ResponseTemplate::new(status).set_body_json(serde_json::json!({ "message": "boom" }));
    for (name, value) in headers {
        template = template.insert_header(*name, *value);
    }
    Mock::given(method("GET"))
        .and(path_regex(r"^/repos/acme/demo/issues$"))
        .respond_with(template)
        .mount(&server)
        .await;
    let provider = GitHubProvider::with_api_base(server.uri());
    let source = Source::new("acme".into(), "demo".into());
    provider.fetch_issues(&source, None).await.unwrap_err()
}

#[tokio::test]
async fn http_401_maps_to_auth_failed() {
    assert!(matches!(issues_error(401).await, AppError::AuthFailed));
}

#[tokio::test]
async fn http_403_maps_to_permission_denied() {
    match issues_error(403).await {
        AppError::PermissionDenied(url) => assert!(url.contains("/repos/acme/demo/issues")),
        other => panic!("expected PermissionDenied, got {other:?}"),
    }
}

#[tokio::test]
async fn http_429_maps_to_rate_limited() {
    assert!(matches!(issues_error(429).await, AppError::RateLimited));
}

#[tokio::test]
async fn http_403_with_zero_rate_limit_remaining_maps_to_rate_limited() {
    let err = issues_error_with_headers(403, &[("x-ratelimit-remaining", "0")]).await;
    assert!(matches!(err, AppError::RateLimited), "got {err:?}");
}

#[tokio::test]
async fn http_403_with_retry_after_maps_to_rate_limited() {
    let err = issues_error_with_headers(403, &[("retry-after", "30")]).await;
    assert!(matches!(err, AppError::RateLimited), "got {err:?}");
}

#[tokio::test]
async fn http_403_with_rate_limit_remaining_maps_to_permission_denied() {
    let err = issues_error_with_headers(403, &[("x-ratelimit-remaining", "42")]).await;
    assert!(matches!(err, AppError::PermissionDenied(_)), "got {err:?}");
}

#[tokio::test]
async fn http_429_with_retry_after_maps_to_rate_limited() {
    let err = issues_error_with_headers(429, &[("retry-after", "30")]).await;
    assert!(matches!(err, AppError::RateLimited), "got {err:?}");
}

#[tokio::test]
async fn http_422_maps_to_provider_with_status_in_message() {
    match issues_error(422).await {
        AppError::Provider(msg) => assert!(msg.contains("422"), "unexpected message: {msg}"),
        other => panic!("expected Provider, got {other:?}"),
    }
}

#[tokio::test]
async fn http_500_maps_to_provider_with_status_in_message() {
    match issues_error(500).await {
        AppError::Provider(msg) => assert!(msg.contains("500"), "unexpected message: {msg}"),
        other => panic!("expected Provider, got {other:?}"),
    }
}

#[tokio::test]
async fn comments_and_reviews_are_fetched_past_the_first_page() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(|req: &wiremock::Request| {
            let second_page = req.url.query_pairs().any(|(k, v)| k == "page" && v == "2");
            let ids = if second_page { 100..150 } else { 0..100 };
            let items: Vec<_> = ids
                .map(|id| {
                    serde_json::json!({
                        "id": id,
                        "body": "text",
                        "state": "COMMENTED",
                        "path": "src/main.rs",
                        "updated_at": "2026-02-01T00:00:00Z",
                        "submitted_at": "2026-02-01T00:00:00Z",
                        "html_url": format!("https://github.com/acme/demo/pull/8#{id}")
                    })
                })
                .collect();
            ResponseTemplate::new(200).set_body_json(items)
        })
        .mount(&server)
        .await;

    let provider = GitHubProvider::with_api_base(server.uri());
    let source = Source::new("acme".into(), "demo".into());

    for result in [
        provider.fetch_issue_comments(&source, "8").await,
        provider.fetch_pull_request_comments(&source, "8").await,
        provider.fetch_pull_request_reviews(&source, "8").await,
        provider
            .fetch_pull_request_review_comments(&source, "8")
            .await,
    ] {
        let snaps = result.unwrap();
        assert_eq!(snaps.len(), 150);
        assert_eq!(snaps[149].remote_id, "149");
    }
}
