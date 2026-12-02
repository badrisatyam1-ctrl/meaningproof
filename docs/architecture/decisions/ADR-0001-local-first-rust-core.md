# ADR-0001: Local-first Rust verification core

Status: Adopted (2026-12-02)

## Context

The core problem is verifying that declared semantic properties of a record survive a data transformation. The first question is where and how that computation runs. Options range from a fully serverless cloud function to an embedded library to a local CLI.

The project's stated principle is local-first before infrastructure and independent verification before central trust. A verification function that requires a network call cannot be verified offline and introduces a trust dependency.

## Decision

The verification core (`meaningproof-core`) runs as a pure function: it takes three byte slices (contract, source, target) and returns a report value. It performs no I/O, reads no clock and uses no randomness. The CLI (`meaningproof-cli`) is a thin adapter that handles file I/O, argument parsing and exit codes.

## Options considered

| Option | Rejected reason |
|---|---|
| Cloud function (REST API) | Requires network; cannot verify offline; introduces a trust dependency; latency and availability concerns |
| Wasm module in a browser | Valid future option; not needed to establish the semantic model |
| Python library | Slower startup; GIL limits parallelism; packaging complexity |
| Go binary | Comparable, but Rust's ownership model eliminates a class of memory errors; exact decimal support in stdlib is weaker |
| Rust pure function (chosen) | No network; no runtime; memory-safe; deterministic; `#![forbid(unsafe_code)]` enforced |

## Consequences

- Reports are deterministic: the same inputs always produce identical bytes, which makes independent verification and regression testing straightforward.
- The core has no dependency on the CLI, OS, file system or clock. Future adapters (HTTP handler, Wasm, language bindings) depend on the core; the core never depends on them.
- Verification does not require a database, broker, cache or cloud credential.
- The first CLI is the only entry point. Batch execution, record matching and streaming require a wrapper adapter, not a change to the core.

## Security implications

A pure function with bounded inputs reduces the attack surface to parsing and arithmetic. Size and depth limits on inputs are enforced at the parsing boundary. No network means no SSRF or DNS-rebinding risk. No randomness means the core is not a source of entropy.

## Interoperability

An independent verifier in another language (TypeScript planned) can be tested against the same test vectors. The core's deterministic behavior is a prerequisite for interoperability; a non-deterministic core would make cross-implementation comparison ambiguous.

## Cost

No runtime infrastructure cost for the verifier itself. Future proof-layer components may require network or storage, but that cost is deferred to a later ADR.

## Revisit conditions

If the semantic evaluation model requires network access for authoritative data (for example a live currency registry or a UCUM service), the access must go through an explicit port and must never cause the core to report PASS silently when the external call fails.
