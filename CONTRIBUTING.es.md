# Contribuir

[English](CONTRIBUTING.md)

Utiliza únicamente datos sintéticos en pruebas, incidencias y pull requests. Para informes de seguridad, sigue [SECURITY.es.md](SECURITY.es.md). Prepara una pull request por cambio coherente.

Las contribuciones se licencian bajo MIT OR Apache-2.0. Cada commit debe incluir un pie `Signed-off-by: Nombre <correo>` que coincida con su autor y certifique el [Developer Certificate of Origin 1.1](https://developercertificate.org/). Usa `git commit -s`; no firmes por otra persona.

Usa la versión de Rust fijada. Antes de enviar el cambio, ejecuta:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
cargo deny check
```

Las nuevas dependencias de producción, los cambios en la API de IRMind y cualquier relajación de controles de seguridad requieren aprobación explícita. Actualiza conjuntamente la documentación para usuarios en inglés y español.
