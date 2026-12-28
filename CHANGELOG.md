# changelog

## 0.7.1 - 2026-12-28

- ci: bump pinned Infrahub version from 1.11.12 to 1.12.7 (closes #111)
- schema: refresh `schema/infrahub.graphql` from Infrahub 1.12.7 and regenerate `test-client`. 1.12 only adds to the schema (number pool ranges, repository activity and delivery, instance preferences) and deprecates `CoreNumberPool`'s `start_range` and `end_range` in favour of `ranges`; codegen leaves the deprecated fields out, as it does every deprecated field
- codegen: a list of edges under an edge's `node` that is not a model, such as the `branches` of a run in 1.12's `InfrahubRepositoryActivity`, is no longer read as a relationship, so its `node` is selected and typed as its own struct (`RepositoryActivityBranchNode`, with `branch_name` and `outcome`) instead of a `PeerRef` that came back with only `__typename`. a model is now a type the query root returns as `Paginated<Model>`, as in the rest of codegen; the output for the 1.11 schema is unchanged
- docs: move the compat table and local quickstart to 1.12.7

## 0.7.0 - 2026-12-05

- ci: check on every push that `test-client` matches what codegen generates from `schema/infrahub.graphql`. the check ran only in the integration job, which is path-filtered and otherwise weekly, so a codegen change could merge with a stale `test-client` (closes #101)
- ci: the integration job now fails when `schema/infrahub.graphql` differs from the schema the pinned Infrahub serves. field, argument and `implements` order are ignored, since Infrahub prints them in an order that varies between server processes
- tests: the hand-written tests for the generated client move from `test-client/tests/` to a new `test-client-tests` crate, so `test-client/` holds only codegen output and `cargo fmt` checks the tests
- client: `Error` is now `#[non_exhaustive]`, so a `match` on it outside this crate needs a `_` arm (refs #102)
- client: a schema fetch, schema snapshot fetch or file download that gets a non-success status, and a graphql request that gets one with no graphql errors in its body, now fails with the new `Error::HttpStatus` (status, body and message, displayed as e.g. `http error: schema fetch returned 404 Not Found`) instead of `Error::GraphQl` with empty `errors`. `is_auth_error` and `is_retryable` read its status as they read `GraphQl`'s, so 401 and 403 are auth errors and 429, 500, 502, 503 and 504 are retried. `GraphQl` now always carries graphql errors (refs #102)
- codegen: the generated `list`, `get_by_id`, `paginate`, `create`, `update`, `upsert` and `delete` now report a response without its `data`, mutation payload or `object` as the new `Error::IncompleteResponse` (`incomplete response: missing data`) instead of `Error::Config` (`config error: missing data`) (refs #102)
- codegen: the generated `paginate` stops once it has seen as many rows as the response's `count`, so a walk no longer requests an empty page after its last one, and a model that fits in one page takes one request instead of two. an empty page still ends the walk. the rule is the new `infrahub::next_offset`. `list` is now documented as returning every matching row, or one page when the filters set `limit` (fixes #102)

## 0.6.0 - 2026-11-13

- codegen: `infrahub-codegen` is now behind the `codegen` feature. run it with `cargo run --features codegen --bin infrahub-codegen -- …`. the crate no longer enables reqwest's `blocking` feature, so library users no longer compile its blocking client
- codegen: `--url` now fetches the schema through `Client`, so a transient failure such as a 503 is retried and the request carries the client's user agent and timeout. `--branch ""` now means no branch, as in the library, instead of sending `?branch=`. without `--token`, or with an empty one, the fetch stays anonymous
- codegen: a set relationship whose peer is a concrete model, such as an artifact's `definition` or a query group's `query`, no longer makes `list`, `get_by_id`, `paginate`, `create`, `update` and `upsert` fail with `missing field` on the peer. the edge's `node` now selects only the peer's `__typename` and `id`, at any depth, and is typed with the new `PeerRef` struct (`PeerRef_` if the schema has its own `PeerRef` type) holding those two, both optional, e.g. `NestedEdgedCoreArtifactDefinition.node: Option<Box<PeerRef>>`; use the peer model's `get_by_id` for the rest
- codegen: a relationship whose peer is an interface, such as a node's `member_of_groups` or a group's `parent`, now selects only the peer's `__typename` and `id` as well, so reading it no longer needs `view` on `CoreGroup` and its kinds. its `node` is typed `PeerRef` instead of the interface's struct, e.g. `NestedEdgedCoreGroup.node: Option<Box<PeerRef>>`, and no longer carries `hfid` or `display_label`. the generic models' own `list`, `get_by_id` and `paginate` still return the interface's struct, e.g. `CoreGroup`, with `hfid` and `display_label`
- codegen: the wrapper of a cardinality-many relationship, such as `CoreRepository`'s `tags`, now selects only its `count` and `edges`, the only fields Infrahub resolves there. selecting its `permissions` made `list`, `get_by_id`, `paginate`, `create`, `update` and `upsert` of a model with a cardinality-many relationship to a concrete model fail with `'permissions'`; that field is now left out of the query and typed `Option` on the 17 `NestedPaginated*` types a model's field returns. an object more than three levels below the root field is now selected with the fields its struct requires, recursively, instead of `{ __typename }`, and a nullable field whose struct requires any is left out at that depth, so `generated()`'s `diff_tree` and `infrahub_reachable_nodes` no longer fail. a non-null object field that closes a cycle of non-null object fields is typed `Option`, since no finite query fills it (none on the 1.11.9 schema)
- ci: bump pinned Infrahub version from 1.11.7 to 1.11.9 (refs #89)
- schema: make `node_metadata` nullable on 31 generic `NestedEdged*` types to match Infrahub 1.11.9. regenerate `test-client`: the existing codegen now selects this metadata, so populated generic relationships return it and empty relationships accept null. generated Rust types are unchanged; codegen retains the workaround for older schemas that declare this metadata non-null
- docs: move the compat table and local quickstart to 1.11.9
- ci: bump pinned Infrahub version from 1.11.9 to 1.11.10 (refs #96). the parsed GraphQL schema has the same types, fields, arguments, descriptions and deprecations as the snapshot, so `schema/infrahub.graphql` and `test-client` are unchanged
- client: a mutation sent with `execute`, `execute_raw` or `execute_operation`, and any `execute_multipart` upload, is no longer retried, since the server may already have applied it and a resend could create an object twice. that includes connect errors and 429s, which can come from a later hop after the server answered with a redirect. queries, schema fetches and downloads retry as before, and `ClientConfig::with_mutation_retries(true)` resends mutations and uploads as before. a document counts as a mutation if it has a `mutation` operation or does not parse
- client: a `Retry-After` hint now only lengthens the backoff instead of replacing it, so `Retry-After: 0` no longer makes repeated 429s and 503s retry back to back. the delay is still capped at 30 seconds
- ci: bump pinned Infrahub version from 1.11.10 to 1.11.12 (closes #103). upstream's GraphQL schema export is identical at 1.11.10, 1.11.11 and 1.11.12, so `schema/infrahub.graphql` and `test-client` are unchanged

## 0.5.1 - 2026-10-25

- ci: bump pinned Infrahub version from 1.11.5 to 1.11.7 (refs #83). the parsed GraphQL schema has the same types, fields, arguments, descriptions and deprecations as the snapshot, so `schema/infrahub.graphql` and `test-client` are unchanged

- codegen: `generated()`'s `account_profile`, `infrahub_task`, `infrahub_task_branch_status` and `infrahub_event` now send queries Infrahub accepts, instead of failing every call with "must have a selection of subfields". a root field whose type is an interface, and an interface-typed `node` with no `node_metadata` beside it, are now selected and typed like relationship peers since 0.5.0: `AccountProfileResponse.account_profile` is `Option<Box<CoreGenericAccount>>`, `TaskNodes.node` is `Option<Box<TaskNodeInterface>>` and `EventNodes.node` is `Option<Box<EventNodeInterface>>`, instead of `Option<serde_json::Value>`. for other schemas, an object with nothing to select is selected as `{ __typename }` instead of with an empty selection, and a non-null field the generated query leaves out is an `Option`
- codegen: without `--crate-name`, codegen now writes `Cargo.toml` when `--out` has none yet, naming the package after the last component of `--out`, so the documented `--out /tmp/infrahub-generated` gives a crate that `infrahub-generated = { path = "/tmp/infrahub-generated" }` can use instead of one cargo cannot read. an existing `Cargo.toml` is left alone, and codegen fails and asks for `--crate-name` when that component is not a valid package name. `--crate-name` still writes `Cargo.toml` every time, and `--infrahub-path` now applies whenever one is written
- codegen: a schema scalar without a built-in mapping, such as `scalar JSON` or `scalar Decimal`, is now typed `serde_json::Value`, like `GenericScalar`, instead of as a Rust type of that name that the generated crate never defines, so a schema declaring a new scalar produces a client that compiles. names on the wire are unchanged

## 0.5.0 - 2026-10-12

- codegen: a relationship whose peer is an interface (an Infrahub generic) now comes back with that peer instead of `node: None`. each interface gets a struct named after it, with the peer's `typename` (its concrete type), `id`, `hfid` and `display_label`, all optional, and the edge's `node` is typed with it, e.g. `NestedEdgedCoreGroup.node: Option<Box<CoreGroup>>`. that fills a group's `parent` in `list`, `get_by_id`, `paginate`, `create`, `update` and `upsert`; a group's `members`, `subscribers` and `children` and a node's `member_of_groups` and `subscriber_of_groups` in `create`, `update` and `upsert` (in `list` these still return only their `count`); and the rows of the generic models' own `list`, `get_by_id` and `paginate`, which now return `CoreGroup`, `CoreNode` and so on instead of an always-empty list of `serde_json::Value`. an attribute's `source` and `owner` stay unselected, and an update whose `object` is an interface still gets no helper
- codegen: an empty cardinality-one relationship to an interface peer, such as a group without a `parent`, no longer makes the generated `list`, `get_by_id`, `paginate`, `create`, `update` and `upsert` fail with `Cannot return null for non-nullable field`. on those edges (`NestedEdgedCoreGroup` and the other `NestedEdged*` types whose peer is an interface) Infrahub declares `node_metadata` non-null but returns `null` when the relationship is empty, so the generated field is now an `Option` and the generated queries no longer select it, which leaves it `None`. raw GraphQL can still ask for it. for this repo's snapshot that is 33 models, among them the six group models and `CoreMenuItem`
- codegen: generated clients now include Infrahub's mutations. a schema with no `schema { ... }` block, which is how Infrahub serves `schema.graphql`, takes its mutation root from the type named `Mutation`, per the GraphQL spec's default root operation names; a `schema` block without `mutation:` still means no mutations. for this repo's snapshot that adds a `generated()` method for each of the 305 mutations and 244 `create`/`update`/`upsert`/`delete` helpers on `api()` model clients, plus new `branch` and `infrahub` api namespaces
- codegen: `api()` gets a `create`, `update` or `upsert` helper only when the mutation's payload has a nullable `object` the generated query selects, and a `delete` helper only when it has a nullable `ok: Boolean`. mutations that match the name pattern but not the shape, such as `DiffUpdate`, `BranchUpdate`, or updates whose `object` is an interface, are left to `generated()` instead of producing a helper that does not compile or always reports `missing object`
- codegen: generated code refers to the runtime crate as `::infrahub`, so a schema namespace named `Infrahub` no longer shadows it in `api/mod.rs`
- codegen: generated input structs omit `None` fields instead of sending `null`. in an update Infrahub reads a `null` relationship as "remove every peer" and a `null` attribute `value` as a new value, so an update that set only a name dropped the node's groups and profiles. `None` now means "leave unchanged": these structs can no longer send an explicit `null` (raw GraphQL still can), and `Some(vec![])` still clears a relationship
- tests: the live smoke tests create and delete their `BuiltinTag`s through the generated `create` and `delete` helpers instead of raw GraphQL, and check that a typed `update` renaming a tag keeps it in its group
- codegen: a schema field, argument or query named `self`, `Self`, `super`, `crate` or `_` now generates `self_`, `super_`, `crate_` or `__` instead of an identifier rustc rejects, and reserved keywords such as `yield`, `try`, `gen` and `abstract` are escaped as raw identifiers, so such schemas produce a client that compiles. names on the wire are unchanged
- codegen: namespace modules and `api()` model accessors are escaped like fields, so a node such as `InfraType` or `PolicyMatch`, or a namespace such as `Crate`, no longer produces a client that does not compile. arguments, input and filter fields, accessors and `generated()` methods that would share an identifier get a trailing `_` instead (`nodeId` beside `node_id` gives `node_id_`), as do arguments named `requestBranch` or `vars`, which clashed with the generated parameters, and a model whose accessor would be `new`. names on the wire are unchanged
- codegen: a schema whose names clash as Rust types now generates a client that compiles: a kind named like a generated helper (`InfraApi`, `InfraDeviceClient`, `InfraDeviceFilters`) or like a name the generated code imports (`Error`, `Value`, `Result`), a type named `Self`, two root fields that share a response struct (`fooBar` and `foo_bar`, or a query and a mutation with one name), `nodeId` beside `node_id` on an object or interface, enum values such as `IN_PROGRESS` beside `InProgress`, and a namespace `Mod`. the clashing generated name gets a trailing `_` (`InfraApi_`, `Error_`, `mod_`); names on the wire are unchanged
- client: a request that cannot be built, such as an upload whose content type is `"text"`, or that the redirect policy rejects, such as a redirect loop, now fails on the first attempt instead of being retried with backoff; `Error::is_retryable` returns `false` for both
- ci: bump pinned Infrahub version from 1.11.4 to 1.11.5 (closes #77). 1.11.5 is a security release for the server's own python dependencies (PyJWT, urllib3, oauthlib, dulwich, fsspec, GitPython) and does not affect this client. its schema has the same types, fields, arguments, descriptions and deprecations as the 1.11.4 snapshot, so `schema/infrahub.graphql` and `test-client` are unchanged
- docs: compat table and the `docs/local-infrahub.md` quickstart move to 1.11.5

## 0.4.5 - 2026-10-06

- ci: bump pinned Infrahub version from 1.11.3 to 1.11.4 (closes #66). the 1.11.4 schema has the same types, fields, arguments, descriptions and deprecations as the 1.11.3 snapshot, so `schema/infrahub.graphql` and `test-client` are unchanged
- client: add `Client::fetch_schema_snapshot` for typed `GET /api/schema` reads using the configured client, branch selection, transient-error retries, and `Retry-After` handling
- ci: bump pinned Infrahub version from 1.11.2 to 1.11.3 (closes #64). the 1.11.3 schema has the same types, fields, arguments, descriptions and deprecations as the 1.11.2 snapshot, so `schema/infrahub.graphql` and `test-client` are unchanged
- schema: Infrahub prints `schema.graphql` in an order that varies between server processes (field and `implements` order), so a byte-level diff of a fresh fetch against the snapshot is not a content change. the 1.11.2 note above that repeated fetches are byte-identical holds only within one process
- docs: compat table and the `docs/local-infrahub.md` quickstart move to 1.11.4

## 0.4.4 - 2026-09-12

- ci: bump pinned Infrahub version from 1.10.6 to 1.11.2, refresh the schema snapshot, regenerate `test-client` (closes #59)
- schema: nineteen new types, none removed. user preferences (`InfrahubSetPreferences`, `EffectivePreferencesType`, `RawPreferencesType`, `PreferenceSource`, `PreferenceWriteScope`, `DateFormat`, `EffectiveDateFormat`, `EffectiveTimezone`), task control (`InfrahubTaskRetry`, `InfrahubTaskCancel`, `TaskAction`, `TaskActionInput`, `TaskActionType`, `TaskError`, `TaskNodeInterface`, `WebhookDeliveryTask`), the `HttpRequest`/`HttpResponse` pair that reports a webhook delivery with secret headers masked, and an `IPAddress` attribute type
- schema: 1.11.2 emits the types of `schema.graphql` in a different order than 1.10.6, so most of the snapshot and `test-client` diff is reordering rather than content. repeated fetches from one instance are byte-identical, so the codegen check in integration CI is unaffected
- docs: compat table covers 1.11.x, and the `docs/local-infrahub.md` quickstart moves from 1.9.6 to the pinned 1.11.2
- docs: correct the compat table for released versions. 0.2.0 pinned 1.8.2 and 0.2.1 pinned 1.8.5, which the single `0.2.x` row collapsed into 1.8.5, and 0.1.x claimed a v1.1.0 CI pin despite predating integration CI

## 0.4.3 - 2026-08-24

- ci: bump pinned Infrahub version from 1.10.0 to 1.10.6, refresh the schema snapshot, regenerate `test-client`
- schema: drop the `Dcim*` and `IpamIpAddress` nodes and the generated `dcim` api module, which are not part of stock Infrahub
- tests: re-enable the three `CoreAccount` smoke tests
- fix: a paginated walk now fails with `Error::PaginationStalled` when a page carries a cursor the walk already used within its last 16 fetches, instead of collecting the same pages without bound; a cursor cycle longer than that window is bounded only by `Paginator::with_max_pages`. `next_page` and `collect_all` compare cursors, so they require `C: PartialEq`
- add `Paginator::with_max_pages` to bound how many pages a walk may fetch; unset by default, and exceeding it is an error rather than a silently truncated result
- add the `Error::PaginationStalled` and `Error::PaginationLimit` variants; neither is classified retryable

## 0.4.2 - 2026-08-07

- honor a server `Retry-After` response header (in seconds) on retryable responses, capping the delay at the existing 30s backoff ceiling; HTTP-date and non-integer values fall back to exponential backoff
- ci: bump pinned Infrahub version from 1.9.8 to 1.10.0; regenerate the `test-client` bindings against the 1.10.0 schema (adds a `dcim` api module and the 1.10.0 event types) and update the compat table

## 0.4.1 - 2026-07-05

- ci: bump pinned Infrahub version from 1.9.7 to 1.9.8
- codegen: fix `to_rust_field` to handle consecutive uppercase characters (acronyms) correctly — `nodeID` now becomes `node_id` instead of `node_i_d`, `hFID` becomes `h_fid` instead of `h_f_i_d`
- codegen: filter field names with consecutive underscores (e.g. `display_label__value`) now collapse to a single underscore in the Rust struct field (e.g. `display_label_value`). wire compatibility is preserved — `serde` and query variables still use the original GraphQL names
- codegen: fix `to_rust_ident` to produce correct PascalCase for enum variants and type names — `ALLOW_DEFAULT` now becomes `AllowDefault` instead of `ALLOWDEFAULT`, `NEED_UPGRADE_REBASE` becomes `NeedUpgradeRebase` instead of `NEEDUPGRADEREBASE`. uppercase clusters are preserved in type names (e.g. `BuiltinIPAddress` stays `BuiltinIPAddress`, `CoreGraphQLQuery` stays `CoreGraphQLQuery`). wire compatibility is preserved via `serde(rename)` attributes

## 0.4.0 - 2026-06-08

- cap retry backoff at 30 seconds; previously the delay grew without bound at high attempt counts
- replace `.expect()` panics in URL builder methods (`graphql_url`, `file_url`, `file_by_hfid_url`, `file_by_storage_id_url`) with `Error::Config` propagation so callers get a typed error instead of a crash on cannot-be-a-base URLs
- fix: `execute_multipart` now retries on transient errors via the same `retry_loop` used by `execute`, `fetch_schema`, and file downloads
- fix: jitter seed falls back to process id instead of zero when `SystemTime` is unavailable, avoiding deterministic retry timing across clients
- fix: `download_bytes` propagates body-read errors instead of silently replacing them with an empty string
- ci: bump pinned Infrahub version from 1.9.4 to 1.9.7
- codegen: handle `FixedGenericScalar` scalar (new in Infrahub 1.9.7) by mapping it to `serde_json::Value`, same as `GenericScalar`
- schema: refresh `schema/infrahub.graphql` against Infrahub 1.9.7 — adds `FixedGenericScalar` scalar, changes `data` field on pool inputs from `GenericScalar` to `FixedGenericScalar`, adds `is_externally_managed: Boolean!` to `CoreGenericAccount`/`CoreAccount`
- test-client: regenerate from updated schema; `CoreAccount` now includes `is_externally_managed`
- ci: skip `CoreAccount` smoke tests due to upstream Infrahub 1.9.7 `is_externally_managed_resolver` race condition; re-enable when upstream is fixed
- add retry with exponential backoff and jitter for transient HTTP errors (5xx, 429, timeouts, connection failures) using the existing `Error::is_retryable()` classifier. retries are enabled by default (`max_retries: 3`) and apply to `execute`, `fetch_schema`, and file download methods. configure via `ClientConfig::with_max_retries`; set to 0 to disable
- schema: remove `is_inherited` field from `schema/infrahub.graphql` to match Infrahub 1.9.4 (upstream fix [opsmill/infrahub#9146](https://github.com/opsmill/infrahub/issues/9146)); generated client code is unchanged since the codegen already skipped this field
- codegen: remove `UNRESOLVABLE_FIELDS` skip-list and `is_inherited` special case, now that the field no longer appears in the upstream schema

## 0.3.0 - 2026-05-06

- ci: bump pinned Infrahub version from 1.8.5 to 1.9.3
- docs: update local-infrahub quickstart to v1.9.3
- add integration smoke tests for the generated typed API layer, exercising list / get_by_id / paginate flows against a live Infrahub instance
- add `test-client` workspace member: a pre-generated client crate from `schema/infrahub.graphql` used by integration tests
- ci: verify generated test client stays in sync with schema; run typed API smoke tests alongside existing raw-query tests
- schema: refresh `schema/infrahub.graphql` against Infrahub 1.9.3
- codegen: skip `is_inherited` in generated selection sets and types. The field is still advertised by the GraphQL schema on every attribute type in 1.9.x but the server no longer resolves it, so any selection that includes it returns an error (tracked upstream at [opsmill/infrahub#9146](https://github.com/opsmill/infrahub/issues/9146))

## 0.2.1 - 2026-04-26

- fix: non-JSON error responses (e.g. nginx 502 pages) now return `Error::GraphQl` with the HTTP status code preserved instead of a misleading `Error::Json`
- codegen: generated `Cargo.toml` now derives its crate version and `infrahub` dependency version from the codegen binary's own package version instead of hardcoding `0.2.0`
- add `Error::is_retryable()` for classifying transient errors (5xx, 429, timeouts, network failures) vs permanent ones (config, parse, client errors)
- return `Result::Err` instead of panicking when a file upload has an invalid MIME content type
- codegen: percent-encode the `--branch` query parameter in schema URLs, matching the library-side fix from 0.2.0
- percent-encode path segments in `graphql_url`, `file_url`, `file_by_hfid_url`, and `file_by_storage_id_url` so branch names with `/` or `#` (and other special characters in node IDs, kinds, etc.) no longer produce malformed URLs
- codegen: generated request builders now return `Result::Err` on serialization failure instead of panicking via `.expect()`
- ci: bump pinned Infrahub version from 1.8.4 to 1.8.5

## 0.2.0 - 2026-03-30

- add file upload support via the GraphQL multipart request spec (`Client::execute_multipart`, `FileUpload`)
- add file download helpers (`Client::download_file`, `download_file_by_hfid`, `download_file_by_storage_id`)
- codegen: skip `@deprecated` fields in generated types and selection sets
- codegen: handle `Upload` scalar type (maps to `Vec<u8>`)
- bump tested Infrahub version from 1.1.x to 1.8.x (CI pinned to 1.8.2)
- bump `thiserror` from 1 to 2

## 0.1.0 - 2026-02-21

- add `ClientConfig::with_http_client` to inject a prebuilt `reqwest::Client` (for proxies, custom tls, shared clients, or tracing middleware)
- add `ClientConfig::with_http_client_builder` to customize the builder after defaults are applied, without replacing the full client
- relax token validation: an empty token is now accepted when `with_http_client` is set, since auth is managed by the caller

## 0.0.2 - 2026-02-08

- codegen: switched CLI help to a shared manpage-style source used by both `--help` and rustdoc docs.
- codegen: `infrahub-codegen --help` now exits successfully (`0`) instead of erroring.
- codegen: breaking change to generated API model grouping; namespace/module grouping now uses acronym-aware identifier splitting and first-word namespace selection.
- codegen: generated `api()` model clients now include `paginate(...)` helpers returning `DynPaginator`, with default connection cursor extraction and offset fallback.
- docs: added a dedicated generated `api()` example (`examples/generated_api.md`) covering list/get and documenting schema-dependent mutation helpers.
- docs: expanded generated `api()` usage in `docs/client.md` and linked the dedicated example from `docs/codegen.md`.

## 0.0.1

- initial release
