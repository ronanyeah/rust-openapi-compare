use poem_openapi::{NewType, Object};
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use utoipa::{IntoParams, PartialSchema, ToSchema};

pub const PORT: u16 = 7272;

#[derive(serde::Deserialize, serde::Serialize, JsonSchema, Object, Clone, utoipa::ToSchema)]
pub struct Foo {
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Copy, JsonSchema, NewType)]
pub struct Wrapper(u8);

impl std::fmt::Display for Wrapper {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl std::ops::Deref for Wrapper {
    type Target = u8;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<u8> for Wrapper {
    fn from(pubkey: u8) -> Self {
        Self(pubkey)
    }
}

impl From<Wrapper> for u8 {
    fn from(wrapper: Wrapper) -> Self {
        wrapper.0
    }
}

impl Serialize for Wrapper {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_u8(self.0)
    }
}

impl<'de> Deserialize<'de> for Wrapper {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = u8::deserialize(deserializer)?;
        Ok(Wrapper(value))
    }
}

impl std::str::FromStr for Wrapper {
    type Err = std::num::ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let value = s.parse::<u8>()?;
        Ok(Wrapper(value))
    }
}

impl PartialSchema for Wrapper {
    fn schema() -> utoipa::openapi::RefOr<utoipa::openapi::schema::Schema> {
        utoipa::openapi::ObjectBuilder::new()
            .schema_type(utoipa::openapi::schema::Type::String)
            .description(Some("Some doc"))
            .into()
    }
}

impl ToSchema for Wrapper {
    fn schemas(
        schemas: &mut Vec<(
            String,
            utoipa::openapi::RefOr<utoipa::openapi::schema::Schema>,
        )>,
    ) {
        schemas.push(("Wrapper".to_string(), Self::schema()));
    }
}

impl IntoParams for Wrapper {
    fn into_params(
        _: impl Fn() -> Option<utoipa::openapi::path::ParameterIn>,
    ) -> Vec<utoipa::openapi::path::Parameter> {
        vec![
            utoipa::openapi::path::ParameterBuilder::new()
                .name("id")
                .parameter_in(utoipa::openapi::path::ParameterIn::Path)
                .required(utoipa::openapi::Required::True)
                .schema(Some(Self::schema()))
                .build(),
        ]
    }
}
