//! operation contract: a graphql document paired with its response type

use serde::de::DeserializeOwned;

/// a graphql document paired with the type its `data` decodes into
///
/// implement it by hand on your own type and run it with
/// [`Client::execute_operation`](crate::Client::execute_operation).
///
/// ```no_run
/// use infrahub::{Client, ClientConfig, Operation};
/// use serde::Deserialize;
///
/// #[derive(Deserialize)]
/// struct Branches {
///     #[serde(rename = "Branch")]
///     branch: Vec<Branch>,
/// }
///
/// #[derive(Deserialize)]
/// struct Branch {
///     name: String,
/// }
///
/// struct ListBranches;
///
/// impl Operation for ListBranches {
///     const QUERY: &'static str = "query { Branch { name } }";
///     type Response = Branches;
/// }
///
/// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
/// let client = Client::new(ClientConfig::new("http://localhost:8000", "token"))?;
/// let response = client.execute_operation::<ListBranches>(None, None).await?;
/// for branch in response.data.map(|data| data.branch).unwrap_or_default() {
///     println!("{}", branch.name);
/// }
/// # Ok(())
/// # }
/// ```
pub trait Operation {
    /// graphql query or mutation string
    const QUERY: &'static str;
    /// response payload type
    type Response: DeserializeOwned;
}
