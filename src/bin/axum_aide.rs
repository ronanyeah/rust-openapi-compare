use aide::axum::{ApiRouter, IntoApiResponse};
use aide::openapi::OpenApi;
use aide::transform::TransformOpenApi;
use aide::transform::TransformOperation;
use axum::response::IntoResponse;
use axum::{
    Extension,
    extract::{Json, Path, State},
    http::StatusCode,
};
use std::sync::Arc;
use wrap::{Foo, Wrapper};

#[derive(serde::Deserialize, schemars::JsonSchema)]
struct MyParams<A> {
    id: A,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut api = OpenApi::default();

    aide::generate::on_error(|error| {
        eprintln!("{:#?}", error);
    });

    aide::generate::infer_responses(true);
    aide::generate::extract_schemas(true);

    let state = App {};

    let router = ApiRouter::new()
        .api_route(
            "/healthz",
            aide::axum::routing::get_with(health_handler, |op| {
                op.description("Check the health of the service.")
                    .response::<200, ()>()
            }),
        )
        .api_route(
            "/num/{id}",
            aide::axum::routing::get_with(num_handler, num_docs),
        )
        .api_route(
            "/word/{id}",
            aide::axum::routing::get_with(word_handler, word_docs),
        )
        .api_route(
            "/body",
            aide::axum::routing::post_with(body_handler, body_docs),
        )
        .api_route(
            "/wrap/{id}",
            aide::axum::routing::get_with(wrap_handler, wrap_docs),
        )
        .route("/openapi.json", aide::axum::routing::get(serve_docs))
        .finish_api_with(&mut api, api_docs)
        // use Arc to avoid memory and performance issues
        .layer(Extension(Arc::new(api)))
        .with_state(state);

    let addr = std::net::SocketAddr::from(([0, 0, 0, 0], wrap::PORT));

    let listener = tokio::net::TcpListener::bind(addr).await?;

    axum::serve(listener, router).await?;

    Ok(())
}

#[derive(Clone)]
pub struct App {}

async fn health_handler() -> impl IntoApiResponse {
    StatusCode::OK
}

async fn serve_docs(Extension(api): Extension<Arc<OpenApi>>) -> impl IntoApiResponse {
    Json(api.as_ref()).into_response()
}

async fn num_handler(
    State(_app): State<App>,
    Path(params): Path<MyParams<u32>>,
) -> impl IntoApiResponse {
    Json(params.id + 1).into_response()
}

async fn word_handler(
    State(_app): State<App>,
    Path(params): Path<MyParams<String>>,
) -> impl IntoApiResponse {
    let val = params.id;
    let res = val.clone() + &val;
    Json(res)
}

async fn body_handler(State(_app): State<App>, Json(val): Json<Foo>) -> impl IntoApiResponse {
    Json(val).into_response()
}

async fn wrap_handler(
    State(_app): State<App>,
    Path(params): Path<MyParams<Wrapper>>,
) -> impl IntoApiResponse {
    let val = params.id;
    let res = *val + 1;
    Json::<Wrapper>(res.into()).into_response()
}

fn num_docs(op: TransformOperation) -> TransformOperation {
    op.description("Get a number and return it incremented by one.")
        .parameter("id", |p: aide::transform::TransformParameter<u32>| {
            p.description("The number to increment.")
        })
        .response_with::<200, Json<u32>, _>(|res| res.description("The number incremented by one."))
}

fn word_docs(op: TransformOperation) -> TransformOperation {
    op.description("Get a word and return it concatenated with itself.")
}

fn body_docs(op: TransformOperation) -> TransformOperation {
    op.description("Post a Foo and get it back.")
        .response_with::<200, Json<Foo>, _>(|res| {
            //res.example(Foo {
            //id: "???".to_string(),
            //})
            res.description("The same Foo object.")
        })
    //.request_with::<Json<Foo>, _>(|req| req.description("A Foo object."))
    //.response_with::<404, (), _>(|res| res.description("todo was not found"))
}

fn wrap_docs(op: TransformOperation) -> TransformOperation {
    op.description("Get a wrapped value and return it incremented by one.")
        .parameter("id", |p: aide::transform::TransformParameter<Wrapper>| {
            p.description("The wrapped value to increment.")
        })
        .response_with::<200, Json<Wrapper>, _>(|res| {
            res.description("The wrapped value incremented by one.")
        })
}

fn api_docs(api: TransformOpenApi) -> TransformOpenApi {
    api.title("Aide axum Open API")
        .summary("An example Todo application")
    //.description(include_str!("README.md"))
    //.tag(Tag {
    //name: "todo".into(),
    //description: Some("Todo Management".into()),
    //..Default::default()
    //})
    //.security_scheme(
    //"ApiKey",
    //aide::openapi::SecurityScheme::ApiKey {
    //location: aide::openapi::ApiKeyLocation::Header,
    //name: "X-Auth-Key".into(),
    //description: Some("A key that is ignored.".into()),
    //extensions: Default::default(),
    //},
    //)
    //.default_response_with::<Json<AppError>, _>(|res| {
    //res.example(AppError {
    //error: "some error happened".to_string(),
    //error_details: None,
    //error_id: Uuid::nil(),
    //// This is not visible.
    //status: StatusCode::IM_A_TEAPOT,
    //})
    //})
}

//let router = router(state, &mut api);
//pub fn router(state: App, api: &mut OpenApi) -> axum::Router<()> {
//
//}
