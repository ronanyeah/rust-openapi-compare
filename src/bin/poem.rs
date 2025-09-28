use poem::{EndpointExt, Route};
use poem_openapi::{ApiResponse, OpenApi, OpenApiService, param, payload};
use wrap::{Foo, Wrapper};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let router = router(App {});

    let addr = std::net::SocketAddr::from(([0, 0, 0, 0], wrap::PORT));

    let listener = poem::listener::TcpListener::bind(addr);

    poem::Server::new(listener).run(router).await?;

    Ok(())
}

#[derive(Clone)]
pub struct App {}

struct ApiDoc;

#[derive(ApiResponse)]
enum MyResponse<A: poem_openapi::types::Type + poem_openapi::types::ToJSON> {
    #[oai(status = 200)]
    Ok(payload::Json<A>),
    //#[oai(status = 404)]
    //NotFound(PlainText<String>),
}

//#[OpenApi(prefix_path = "/v1/:customer_id", tag = "MyTags::V1")]
#[OpenApi]
impl ApiDoc {
    //#[oai(path = "/", method = "get")]
    //async fn index(&self) -> poem_openapi::payload::PlainText<&'static str> {
    //poem_openapi::payload::PlainText("Hello World")
    //}

    #[oai(path = "/healthz", method = "get")]
    async fn healthz(&self) -> () {
        //
    }

    #[oai(path = "/num/:id", method = "get")]
    async fn num(&self, id: param::Path<u32>) -> poem::Result<MyResponse<u32>> {
        Ok(MyResponse::Ok(payload::Json(*id + 1)))
    }

    #[oai(path = "/word/:id", method = "get")]
    async fn word(&self, id: param::Path<String>) -> poem::Result<MyResponse<String>> {
        let res = id.clone() + &id;
        Ok(MyResponse::Ok(payload::Json(res)))
    }

    #[oai(path = "/body", method = "post")]
    async fn body(&self, body: payload::Json<Foo>) -> poem::Result<MyResponse<Foo>> {
        Ok(MyResponse::Ok(payload::Json((*body).clone())))
    }

    #[oai(path = "/wrap/:id", method = "get")]
    async fn wrap(&self, id: param::Path<Wrapper>) -> poem::Result<MyResponse<Wrapper>> {
        let res = **id + 1;
        Ok(MyResponse::Ok(payload::Json(res.into())))
    }
}

pub fn router(state: App) -> impl poem::Endpoint {
    //let api_service = OpenApiService::new((ApiDoc, ApiDoc2), "Wraptest", "1.0.0");
    let api_service = OpenApiService::new(ApiDoc, "Wraptest", "1.0.0");

    let spec = api_service.spec();
    let router = Route::new()
        .nest("/", api_service)
        .at(
            "/openapi.json",
            poem::endpoint::make_sync(move |_| spec.clone()),
        )
        .data(state);

    router
}
