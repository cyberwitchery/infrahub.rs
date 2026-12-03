# developer docs

this section covers contributor workflows and local validation steps.

## build and test

```bash
cargo build --all-features
cargo test --all-features
```

## lint and format

```bash
cargo clippy --all-targets --all-features
cargo fmt --all
```

## docs build

```bash
RUSTDOCFLAGS="--cfg docsrs" cargo doc --all-features --no-deps
```

open locally:

- [target/doc/infrahub/index.html](../target/doc/infrahub/index.html)

## scripts

- assurance: `./scripts/run_assurance.sh`
- static analysis: `./scripts/run_static.sh`
- smoke tests: `./scripts/run_smoke.sh`

## schema + codegen

refresh schema snapshot:

```bash
INFRAHUB_URL=http://localhost:8000 INFRAHUB_TOKEN=token ./scripts/update_schema.sh
```

generate a full typed client from a schema snapshot:

```bash
cargo run --features codegen --bin infrahub-codegen -- --schema /path/to/schema.graphql --out /tmp/infrahub-generated
```

regenerate `test-client` from the snapshot, keeping its `Cargo.toml`:

```bash
cargo run --features codegen --bin infrahub-codegen -- --schema schema/infrahub.graphql --out test-client
```

ci's `test-client-fresh` job fails when `test-client/src` differs from that
output after rustfmt, and the integration job's `schema_snapshot` test fails
when `schema/infrahub.graphql` differs from the pinned Infrahub's schema in
anything but field, argument and `implements` order. `test-client/` holds only
codegen output; the hand-written tests for it live in `test-client-tests/`.
