use axum::{
    extract::{Json, Path, State},
    http::StatusCode,
};
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use wrap::{Foo, Wrapper};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let router = router(App {});

    let addr = std::net::SocketAddr::from(([0, 0, 0, 0], wrap::PORT));

    let listener = tokio::net::TcpListener::bind(addr).await?;

    axum::serve(listener, router).await?;

    Ok(())
}

#[derive(OpenApi)]
#[openapi(info(title = "Wraptest", version = "1.0.0"))]
struct ApiDoc;

#[derive(Clone)]
pub struct App {}

pub fn router(state: App) -> axum::Router<()> {
    let rtt = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .routes(utoipa_axum::routes!(health_handler))
        .routes(utoipa_axum::routes!(num_handler))
        .routes(utoipa_axum::routes!(word_handler))
        .routes(utoipa_axum::routes!(body_handler))
        .routes(utoipa_axum::routes!(wrap_handler))
        .with_state(state);

    let (router, api) = rtt.split_for_parts();

    let router_with_schema =
        router.route("/openapi.json", axum::routing::get(|| async { Json(api) }));

    router_with_schema
}

#[utoipa::path(
    get,
    path = "/healthz",
    responses(
        (status = 200)
    )
)]
async fn health_handler() -> StatusCode {
    StatusCode::OK
}

#[utoipa::path(
    get,
    path = "/num/{id}",
    responses(
        (status = 200, body = u32)
    )
)]
async fn num_handler(
    State(_app): State<App>,
    Path(val): Path<u32>,
) -> Result<Json<u32>, (StatusCode, String)> {
    let res = val + 1;
    Ok(Json(res.into()))
}

#[utoipa::path(
    get,
    path = "/word/{id}",
    responses(
        (status = 200, body = String)
    )
)]
async fn word_handler(
    State(_app): State<App>,
    Path(val): Path<String>,
) -> Result<Json<String>, (StatusCode, String)> {
    let res = val.clone() + &val;
    Ok(Json(res.into()))
}

#[utoipa::path(
    post,
    path = "/body",
    responses(
        (status = 200, body = Foo)
    )
)]
async fn body_handler(
    State(_app): State<App>,
    Json(val): Json<Foo>,
) -> Result<Json<Foo>, (StatusCode, String)> {
    Ok(Json(val.into()))
}

#[utoipa::path(
    get,
    path = "/wrap/{id}",
    // required
    params(
        ("id" = Wrapper, Path)
    ),
    responses(
        (status = 200, body = Wrapper)
    )
)]
async fn wrap_handler(
    State(_app): State<App>,
    Path(val): Path<Wrapper>,
) -> Result<Json<Wrapper>, (StatusCode, String)> {
    let res = *val + 1;
    Ok(Json(res.into()))
}
