//! Embedded gzipped workspace app bundle (`packages/app/dist/`).
//!
//! Pre-compressed assets live under `crates/f-office-cli/assets/app/` (zero Wasm) so Rust builds
//! require no Node.js toolchain. Clients advertising `Accept-Encoding: gzip` receive the embedded
//! bytes directly with zero copying; other clients get transparent decompression via `flate2`.
//! Static bundles use `Cache-Control: no-cache` + content-hashed `ETag` (`304 Not Modified`) so
//! browsers pick up upgraded `foffice` builds immediately on normal reload without hard refresh.

use std::io::Read as _;
use std::sync::OnceLock;

use axum::extract::Path as AxumPath;
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use flate2::read::GzDecoder;

use crate::http::sha256_hex;

const INDEX_HTML_GZ: &[u8] = include_bytes!("../../assets/app/index.html.gz");
const APP_JS_GZ: &[u8] = include_bytes!("../../assets/app/app.js.gz");
const APP_CSS_GZ: &[u8] = include_bytes!("../../assets/app/app.css.gz");
const FAVICON_SVG_GZ: &[u8] = include_bytes!("../../assets/app/favicon.svg.gz");

fn static_etag(slot: &'static OnceLock<HeaderValue>, bytes: &'static [u8]) -> &'static HeaderValue {
    slot.get_or_init(|| {
        let digest = sha256_hex(bytes);
        let tag = format!("\"{}\"", &digest[..16]);
        HeaderValue::from_str(&tag).unwrap_or_else(|_| HeaderValue::from_static("\"0\""))
    })
}

static APP_JS_ETAG: OnceLock<HeaderValue> = OnceLock::new();
static APP_CSS_ETAG: OnceLock<HeaderValue> = OnceLock::new();
static FAVICON_ETAG: OnceLock<HeaderValue> = OnceLock::new();

/// Serves the embedded workspace index page (`GET /` and `GET /d/...`).
pub(crate) async fn serve_index(headers: HeaderMap) -> Response {
    serve_gz_asset(
        &headers,
        INDEX_HTML_GZ,
        "text/html; charset=utf-8",
        "no-store",
        None,
    )
}

/// Serves the embedded F-Office SVG favicon (`GET /favicon.svg` and `GET /favicon.ico`).
pub(crate) async fn serve_favicon(headers: HeaderMap) -> Response {
    serve_gz_asset(
        &headers,
        FAVICON_SVG_GZ,
        "image/svg+xml",
        "no-cache",
        Some(static_etag(&FAVICON_ETAG, FAVICON_SVG_GZ)),
    )
}

/// Serves embedded static UI assets under `GET /assets/{*path}`.
pub(crate) async fn serve_asset(AxumPath(path): AxumPath<String>, headers: HeaderMap) -> Response {
    match path.as_str() {
        "app.js" => serve_gz_asset(
            &headers,
            APP_JS_GZ,
            "application/javascript; charset=utf-8",
            "no-cache",
            Some(static_etag(&APP_JS_ETAG, APP_JS_GZ)),
        ),
        "app.css" => serve_gz_asset(
            &headers,
            APP_CSS_GZ,
            "text/css; charset=utf-8",
            "no-cache",
            Some(static_etag(&APP_CSS_ETAG, APP_CSS_GZ)),
        ),
        _ => (StatusCode::NOT_FOUND, "asset not found").into_response(),
    }
}

fn serve_gz_asset(
    req_headers: &HeaderMap,
    gz_bytes: &'static [u8],
    content_type: &'static str,
    cache_control: &'static str,
    etag: Option<&'static HeaderValue>,
) -> Response {
    if let Some(tag) = etag
        && let Ok(tag_str) = tag.to_str()
        && req_headers
            .get(header::IF_NONE_MATCH)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|raw| {
                raw.split(',')
                    .map(str::trim)
                    .any(|candidate| candidate == "*" || candidate == tag_str)
            })
    {
        let mut resp = StatusCode::NOT_MODIFIED.into_response();
        resp.headers_mut().insert(header::ETAG, tag.clone());
        resp.headers_mut().insert(
            header::CACHE_CONTROL,
            HeaderValue::from_static(cache_control),
        );
        return resp;
    }

    let accepts_gzip = req_headers
        .get(header::ACCEPT_ENCODING)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|enc| enc.to_ascii_lowercase().contains("gzip"));

    let mut response = if accepts_gzip {
        let mut resp = (StatusCode::OK, gz_bytes).into_response();
        resp.headers_mut()
            .insert(header::CONTENT_ENCODING, HeaderValue::from_static("gzip"));
        resp
    } else {
        let mut plain = Vec::new();
        let mut decoder = GzDecoder::new(gz_bytes);
        if decoder.read_to_end(&mut plain).is_err() {
            return (StatusCode::INTERNAL_SERVER_ERROR, "asset decode failed").into_response();
        }
        (StatusCode::OK, plain).into_response()
    };

    response
        .headers_mut()
        .insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static(cache_control),
    );
    if let Some(tag) = etag {
        response.headers_mut().insert(header::ETAG, tag.clone());
    }
    response
        .headers_mut()
        .insert(header::VARY, HeaderValue::from_static("Accept-Encoding"));
    response
}
