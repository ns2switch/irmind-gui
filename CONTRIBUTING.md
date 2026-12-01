# Contributing

[Español](CONTRIBUTING.es.md)

Use only synthetic data in tests, issues, and pull requests. Follow [SECURITY.md](SECURITY.md) for security reports. Keep one pull request per coherent change.

Contributions are licensed under MIT OR Apache-2.0. Every commit must include a `Signed-off-by: Name <email>` trailer matching its author, certifying the [Developer Certificate of Origin 1.1](https://developercertificate.org/). Use `git commit -s`; do not sign for another person.

Use the pinned Rust toolchain. Before submitting, run:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
cargo deny check
```

New production dependencies, changes to the IRMind API, and any relaxation of security controls require explicit maintainer approval. Update English and Spanish user-facing documentation together.
