# Security policy

[Español](SECURITY.es.md)

This project is not yet a usable application. Use synthetic data only and never include credentials, passphrases, real evidence or personal information in a report.

For a security problem, open an issue with a minimal synthetic reproducer. If private contact is needed, request it in an issue without technical details; a maintainer can arrange a channel. Do not send secrets or real evidence.

IRMind remains responsible for authorization, custody and signing. New dependencies, API changes and relaxed controls require explicit maintainer approval.

## Passphrase handling

The experimental RPC framing code takes ownership of a `zeroize::Zeroizing` passphrase buffer and constructs its secret-bearing frame in another zeroizing buffer. Both are wiped on ordinary return and error paths. This does not erase copies held in JavaScript strings, the WebView, Tauri, the input method, operating system, clipboard, kernel pipe buffers, swap, crash dumps, or IRMind. A UI must disable clipboard and history and establish that its input stack meets the engine contract before enabling this route. The framing code is not yet a complete approval client.
