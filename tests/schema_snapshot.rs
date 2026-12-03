use std::collections::BTreeSet;

use graphql_parser::schema::{parse_schema, Definition, TypeDefinition};
use infrahub::{Client, ClientConfig};

fn canonical_definitions(schema: &str) -> BTreeSet<String> {
    let mut doc = parse_schema::<String>(schema).expect("schema parses");
    for definition in &mut doc.definitions {
        match definition {
            Definition::TypeDefinition(TypeDefinition::Object(ty)) => {
                ty.fields.sort_by(|a, b| a.name.cmp(&b.name));
                ty.implements_interfaces.sort();
            }
            Definition::TypeDefinition(TypeDefinition::Interface(ty)) => {
                ty.fields.sort_by(|a, b| a.name.cmp(&b.name));
                ty.implements_interfaces.sort();
            }
            Definition::TypeDefinition(TypeDefinition::InputObject(ty)) => {
                ty.fields.sort_by(|a, b| a.name.cmp(&b.name));
            }
            _ => {}
        }
    }
    doc.definitions.iter().map(ToString::to_string).collect()
}

#[cfg_attr(miri, ignore)]
#[tokio::test]
async fn schema_snapshot_matches_server() {
    let base_url =
        std::env::var("INFRAHUB_URL").unwrap_or_else(|_| "http://localhost:8000".to_string());
    let token = match std::env::var("INFRAHUB_TOKEN") {
        Ok(token) => token,
        Err(_) => return,
    };

    let client = Client::new(ClientConfig::new(base_url, token)).expect("client");
    let server = canonical_definitions(&client.fetch_schema(None).await.expect("fetch schema"));
    let snapshot = canonical_definitions(include_str!("../schema/infrahub.graphql"));

    let only_snapshot: Vec<&String> = snapshot.difference(&server).collect();
    let only_server: Vec<&String> = server.difference(&snapshot).collect();
    assert!(
        only_snapshot.is_empty() && only_server.is_empty(),
        "schema/infrahub.graphql differs from the server; refresh it with scripts/update_schema.sh\n\
         only in the snapshot:\n{}\nonly on the server:\n{}",
        only_snapshot.iter().map(|d| d.as_str()).collect::<Vec<_>>().join("\n"),
        only_server.iter().map(|d| d.as_str()).collect::<Vec<_>>().join("\n"),
    );
}
