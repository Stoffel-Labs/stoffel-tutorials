# Stoffel Tutorials

Runnable tutorials for Rust developers building privacy-first applications with Stoffel.

The series is app-led. Start with the real app-shaped tutorial, then use the focused tutorials to deepen the mental models behind it.

```text
1. Private matchmaking app: see the full Rust + Stoffel app boundary.
2. Private lottery reveal boundary: learn authorized outputs in isolation.
3. N-party Battleship hidden state: learn private state transitions and recipient-specific views.
```

The mental model shift is:

```text
Normal app design: What data do we collect, store, and query?
Privacy-first design: What facts are allowed to become known, to whom, and when?
MPC app design: Which private inputs should be computed over, and what minimal outputs should be revealed?
```

Throughout the tutorials, an **authorized output** is a computed fact the app is allowed to reveal to a named recipient. The matcher may reveal the final match. The lottery may reveal the winner. Battleship may reveal hit/miss under the chosen reveal policy. Private inputs and intermediate state are different: they are used for the computation, but they are not automatically returned to the app or shown to every participant.

## Start here

### 1. Private matchmaking app

[Private Matchmaking](tutorials/02-private-matchmaking/README.md) is the flagship tutorial. It is the most app-shaped example in the series: a Rust service routes a matching round while Stoffel computes over private feature and preference vectors.

Use it first if you want to see:

- domain data and client-owned private payloads;
- a Rust service boundary around the Stoffel SDK;
- a StoffelLang private computation boundary;
- local MPC testing;
- a final match as the authorized output;
- tests that distinguish normal platform visibility from private intermediate state.

### 2. Private lottery reveal boundary

[Private Lottery](tutorials/01-private-lottery/README.md) is a focused concept tutorial. It teaches how to reveal one authorized result without exposing the full private decision board.

Use it when you want to understand private inputs, private random tickets, private comparisons, and one opened winner index.

### 3. N-party Battleship hidden state

[N-party Battleship](tutorials/03-n-party-battleship/README.md) is a focused concept tutorial. It teaches private state transitions and recipient-specific reveal policies.

Use it when you want to understand hidden board state, private hit-mask updates, public liveness state, and policy-dependent views.

### Quickstart

[Rust SDK Quickstart](tutorials/00-rust-sdk-quickstart/README.md) is the smallest app-shaped SDK path. Use it when you want the minimum project before the full matchmaking tutorial.

## What each tutorial includes

Each tutorial includes:

- `normal/`: trusted-server Rust implementation for comparison;
- `private/`: Rust model of the privacy boundary and authorized output shape;
- `src/main.stfl`: runnable StoffelLang private computation;
- optional imported `.stfl` helper modules in `src/` for examples that need reusable MPC building blocks;
- `src/app.rs`: app-shaped Rust service/client boundary that compiles the Stoffel program with the Rust SDK, validates `ClientStore` inputs, runs local MPC through the SDK, and maps the authorized output back into domain types;
- `src/client.rs`: client-side Rust payload code using SDK value traits so each participant/dater/player owns the private inputs for their client slot;
- `src/bin/*client*.rs`: runnable client binaries that show the private input payload each client contributes;
- `src/main.rs`: small sample application entrypoint that calls the app service;
- `Stoffel.toml`: project manifest for `stoffel status`, `check`, `build`, and `run`;
- `tests/`: Rust correctness tests for the tutorial logic;
- `mental-model.md`: the privacy-first design shift.

## Run all Rust tutorial tests

```bash
cargo test
```

## Run the Rust app integrations

```bash
cargo run -p private-matchmaking-tutorial
cargo run -p private-matchmaking-tutorial --bin dater_client -- alice 0 proposer 1,0 1,0

cargo run -p private-lottery-tutorial
cargo run -p private-lottery-tutorial --bin participant_client -- alice 0 true

cargo run -p n-party-battleship-tutorial
cargo run -p n-party-battleship-tutorial --bin battleship_client -- attacker alice 2
```

## Check and run the Stoffel projects

```bash
for tutorial in tutorials/*; do
  (cd "$tutorial" && stoffel status --verbose && stoffel check && stoffel build)
done
```

Then run each tutorial's `stoffel run` command from its README. The first line of each `src/main.stfl` also includes the local `# run-args:` flags.

Sample commands:

```bash
cd tutorials/02-private-matchmaking
stoffel run src/main.stfl --client-input 0=1,0,1,0 --client-input 1=0,1,1,0 --client-input 2=1,0,0,1 --client-input 3=1,0,0,1 --client-input 4=0,1,1,0 --client-input 5=1,0,1,0 --timeout-secs 600

cd ../01-private-lottery
stoffel run --client-input 0=1 --client-input 1=1 --client-input 2=1 --timeout-secs 240

cd ../03-n-party-battleship
stoffel run --client-input 0=2 --client-input 1=0,1,1,0,0,0,0,0,2 --timeout-secs 600
```

## Privacy vocabulary

See [shared/glossary.md](shared/glossary.md) for the terms used throughout the series: private inputs, public inputs, authorized outputs, leakage policy, private state transitions, and trusted referee removal.
