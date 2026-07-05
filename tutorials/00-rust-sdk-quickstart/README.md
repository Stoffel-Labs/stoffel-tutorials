# Rust SDK Quickstart: Private Approval Tally

This is a full Stoffel project shaped like `stoffel init`, plus a Rust application around it. The Rust code is intentionally organized like an app: domain models, client payloads, a repository, a service boundary, tests, and a small binary entrypoint.

The example is a private approval tally for a feature launch. The normal app owns the proposal record, requester, public voter roster, approval threshold, and persistence. Each voter contributes one private yes/no bit through Stoffel `ClientStore`. The Stoffel program opens only the aggregate yes-vote count. The app maps that opened result back into a launch decision.

## Project map

- `Stoffel.toml`: Stoffel project manifest.
- `src/main.stfl`: private MPC program compiled by both the CLI and Rust SDK.
- `Cargo.toml`: Rust app crate using `stoffel-rust-sdk`, `tokio`, and `stoffel-bindgen`.
- `build.rs`: generates typed Stoffel bindings from `src/main.stfl`, matching the `stoffel init` Rust wrapper pattern.
- `src/lib.rs`: exports the application modules and includes generated Stoffel bindings from `OUT_DIR`.
- `src/domain.rs`: ordinary product types: `LaunchProposal`, `ApprovalRound`, public voter roster, and `LaunchApprovalDecision`.
- `src/client.rs`: client-side private vote payload type. Each logical voter owns one client slot.
- `src/repository.rs`: in-memory app repository for public round metadata and opened decisions.
- `src/app.rs`: application service boundary. It validates the request, records public metadata, calls the Stoffel tally engine, and persists the opened decision.
- `src/main.rs`: sample app entrypoint. It creates a proposal, gathers voter payloads, calls the service, and prints the decision.
- `src/bin/voter_client.rs`: tiny client payload demo for one voter.
- `src/plaintext.rs`: trusted-server baseline used by tests to show what the private version avoids exposing.
- `tests/quickstart.rs`: Rust tests for app-layer shape, payload encoding, and the plaintext baseline.

## What the Rust SDK owns

The app service keeps ordinary application state in Rust. Only the sensitive tally crosses into Stoffel:

1. `LaunchApprovalRequest` carries public proposal metadata and public voter slots.
2. `VoterClient` carries the private vote payload for its client slot.
3. `StoffelPrivateTallyEngine` compiles `src/main.stfl`, attaches each client payload with `with_client_input`, validates input shape, and runs local MPC with `runtime.local_network().entry("main").run().await`.
4. The Stoffel program opens one value: the aggregate yes-vote count.
5. The Rust app applies the ordinary product policy: `yes_votes >= approvals_required`.

The repository never needs each voter's ballot. It records the public round metadata and the opened decision.

## Run the Rust app path

From the workspace root:

```sh
cargo test -p rust-sdk-quickstart
cargo run -p rust-sdk-quickstart --bin voter_client -- alice product 0 yes
cargo run -p rust-sdk-quickstart
cargo run -p rust-sdk-quickstart -- alice:product:0:yes bob:security:1:no cara:infra:2:yes
```

Expected app output:

```text
proposal feature-flag-private-beta (Enable private beta launch for three design partners) requested by devrel: 2/2 approvals across 3 private voter clients => passed
```

## Run the Stoffel project path

From this project directory:

```sh
stoffel status --verbose
stoffel check
stoffel build
stoffel run --client-input 0=1 --client-input 1=0 --client-input 2=1 --timeout-secs 180
```

Expected CLI output: `2` or a result list containing `2`, depending on the installed CLI display format.

## Try a different cohort

The Stoffel program uses `ClientStore.get_number_input_clients()`, so the local run can use any contiguous client slots starting at `0`:

```sh
cargo run -p rust-sdk-quickstart -- alice:product:0:yes bob:security:1:no cara:infra:2:no dan:eng:3:yes
stoffel run --client-input 0=1 --client-input 1=0 --client-input 2=0 --client-input 3=1 --timeout-secs 180
```

Keep the slots contiguous. The tutorial source loads slots `0..n`; a missing slot means the app cannot know which private input belongs to which public voter.
