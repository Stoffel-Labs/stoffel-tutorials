# N-party Battleship Hidden State

## 1. What we are building

A focused tutorial for hidden-state mental models. It starts as a normal two-player trusted-referee app, generalizes to n players, then redraws the architecture as a private state machine.

By the end, you should be able to:

- explain why an omniscient game server is a privacy and fairness problem;
- distinguish public liveness state from hidden board state;
- describe recipient-specific reveal policies for a shot result;
- run the Rust app path and direct Stoffel CLI path;
- read the encoded hit/fresh-hit/sunk output as the authorized result for one transition.

The privacy problem is concrete: a plaintext god-view board lets operators leak hidden ships, coach a favored player, expose more state than a support dispute requires, or feed live strategy into analytics. The private version still coordinates gameplay and reveals the selected shot result, but it keeps unshot cells, hit masks, remaining health, and hidden coordinates out of non-recipient views.

The required progression is:

```text
2-player Battleship
→ n-player Battleship
→ n-player privacy-first Battleship
→ n-party MPC Battleship
```

## 2. The normal app version

`normal/battleship.rs` stores every board in the server process. It validates shots, updates hit state, emits combat logs, and determines elimination.

In two-player Battleship that may feel natural: the server is the referee. In n-player Battleship it becomes more dangerous because the same omniscient service now sees every hidden board across a multiplayer game.

## 3. What the trusted server learns

The trusted server learns:

- every player's hidden board;
- every unshot ship location;
- every previous shot;
- every hit mask;
- current ship health;
- target choices;
- combat transcript;
- eliminated players and final winner.

In a real product, that knowledge can leak through logs, analytics, support tools, spectator features, admin panels, replays, or debugging snapshots. That creates concrete harms: a spectator feature can reveal Bob's unshot ships, an admin panel can let an operator coach a favored player, analytics can infer private strategy from hidden hit masks, and a support snapshot can settle a dispute by exposing more board state than any participant should see during play.

## 4. The privacy-first redesign

Privacy-first Battleship is not a normal app with encrypted board fields. It is a state machine with authorized views. The goal is not to say "the server learns less" in the abstract; it is to prevent/minimize specific misuse paths where operators, spectators, bystanders, eliminated players, support tools, or analytics jobs learn hidden ship locations, unshot cells, private coordinates, or remaining health before the game rules allow it.

Each reveal policy answers a recipient-specific question: after Alice shoots Bob, who learns the coordinate, who learns hit/miss, who learns sunk or eliminated status, and who never sees Bob's unshot board cells? “Policy” here means a product reveal rule, not a legal approval workflow.

In tutorial terms, the facts opened by that rule are the **authorized outputs**. The **reveal boundary** separates those opened results from Bob's hidden board cells, hit mask, and remaining health.

A shot transition asks:

```text
Given private target board state and a shot coordinate, what is each participant allowed to learn after this action?
```

For n players, adding more players is not just scaling. It changes the privacy surface: bystanders, spectators, and eliminated players may have different authorized views.

## 5. Private inputs, public inputs, and authorized outputs

| Data / fact | Private? | Public? | Revealed to whom? | When? | Why? |
| --- | --- | --- | --- | --- | --- |
| Player list | No | Yes | All players | Before game | Needed for turn order |
| Turn order | No | Yes | All players | During game | Needed for playability |
| Target player | Usually public | Usually yes | All or selected players | On shot | Needed for game flow |
| Shot coordinate | Policy-dependent | Maybe | Attacker/target/everyone depending policy | On shot or later | Prevents bystanders and spectators from learning hidden coordinates unless the product deliberately reveals them |
| Board cells | Yes | No | Bob knows his own submitted board; the computation does not reveal it to attacker, other players, spectators, operators, support tools, or analytics jobs | Never directly during play | Prevents leaked ships, operator coaching, and strategy spoilage |
| Hit mask | Yes | No | Not revealed to attacker, other players, spectators, operators, support tools, or analytics jobs | Never directly during play | Prevents analytics, support exports, or bystanders from reconstructing unshot positions and live strategy |
| Hit/miss | Authorized output | Policy-dependent | Attacker/target/everyone depending policy | After shot | Core game feedback |
| Sunk/eliminated | Policy-dependent | Often public | All or selected players | After update | Reveals only progress facts the game needs, not the remaining board state behind them |
| Winner | No after reveal | Yes | All players | End of game | Final authorized output |

## Reveal policies

### 1. Public combat log

Everyone sees:

```text
Alice shot Bob at D4: hit.
```

This is closest to a conventional game transcript. Every player learns the coordinate and result. Alice, other players, spectators, operators, support tools, and analytics jobs still should not receive Bob's unshot board cells unless the game explicitly allows a later review.

### 2. Private result

Alice and Bob see the coordinate and hit/miss result. Everyone else sees only:

```text
Alice shot Bob.
```

Bystanders do not learn the coordinate or hit/miss result. Alice and Bob learn the result needed to continue the game. Alice, bystanders, spectators, operators, support tools, and analytics jobs still should not receive Bob's unshot board cells.

### 3. Delayed reveal

During play, details stay hidden. After elimination or game end, selected logs may be revealed for audit, replay, or dispute resolution. Bob's full board is revealed only if the game rules explicitly allow post-game review, and only to the recipients named by that rule.

## Operator knowledge

The operator can coordinate turns and public liveness state. The operator should not have god-view access to all boards, unshot locations, private hit masks, or hidden shot details unless the game rules name the operator as a recipient for a specific review or dispute workflow. Keeping that state private prevents the operator from leaking a hidden board in chat, using an admin view to advise a player, debugging a complaint by showing a secret coordinate, or feeding live strategy data into analytics.

## Leakage policy

Every reveal policy leaks something. A public combat log leaks target coordinates and results. A private-result policy leaks less to bystanders but still tells attacker and target the result. A delayed reveal policy protects live strategy but may reveal logs later. The tutorial forces that choice to be explicit. The privacy boundary prevents the chosen policy from silently expanding into a full-board transcript: bystanders cannot reconstruct Bob's unshot ships from a support export, eliminated players cannot follow live hidden coordinates through analytics, and spectators cannot learn remaining health unless the product deliberately reveals it.

## 6. The Stoffel/MPC implementation

Code map:

- `normal/battleship.rs`: trusted-referee baseline with full plaintext board visibility.
- `private/battleship.rs`: Rust model of reveal policies and authorized views.
- `src/mpc_helpers.stfl`: reusable private comparison, equality, bit, and oblivious-read helpers.
- `src/main.stfl`: private shot transition over board, hit mask, remaining health, and shot index.
- `src/client.rs`: attacker and target-board payload code.
- `src/app.rs`: Rust SDK integration that generates a board-length-specific input shell, runs MPC, and decodes the shot result.
- `tests/`: checks trusted-referee visibility, private-result policy, hit/miss, eliminated, and winner behavior.

`src/main.stfl` implements one meaningful private state transition over a 2x2 board. The missing MPC building blocks are factored into `src/mpc_helpers.stfl`, then imported by the game-specific app file.

Private inputs:

```text
board[0..3]       target player's hidden board cells
hit_mask[0..3]    target player's previous hit state
remaining_before  target player's private remaining ship cells
shot_index        coordinate to check
```

The program computes:

1. `oblivious_read(board, shot_index)` so every cell is touched and the coordinate access pattern is hidden.
2. `oblivious_read(hit_mask, shot_index)` to detect repeated shots without opening the mask.
3. `fresh_hit = hit * not(already_hit)`.
4. An updated private hit mask for every cell.
5. `remaining_after = remaining_before - fresh_hit`.
6. `sunk = remaining_after == 0`.
7. Authorized output encoded as `100*hit + 10*fresh_hit + sunk`.

The helper module uses ordinary `+`, `-`, and `*` operators over `Share` values for secret arithmetic, and the main file uses typed `secret int64` values for private board cells, hit masks, remaining health, and the shot index. Explicit `Share.*` calls remain only where the program needs randomness, constants, retagging, or reveal points.

The Rust app path models a game-service boundary. `src/main.stfl` now exposes a generalized `resolve_private_shot(board, hit_mask, remaining_before, shot_index, cell_count, l, kappa)` helper. The checked-in CLI walkthrough loads a 2x2 sample board, but the helper works over a public-length board list. `src/client.rs` defines attacker and target-board client software. The attacker client owns slot 0 and contributes the private shot coordinate; the target client owns slot 1 and contributes the hidden board, hit mask, and remaining ship cells. `src/app.rs` defines `PrivateBattleshipService`, `ShotCommand`, and `AuthorizedShotResult`. The service writes a count-specific input-loading entrypoint for the target board length, attaches both clients with `with_client_input(client_slot, ...)`, compiles the generated entrypoint with the Rust SDK, validates the client input shape, runs the local MPC network through the SDK, and decodes the authorized shot result back into the game domain. `src/main.rs` accepts shot args and calls that service directly.

For the sample command, the output is `110`:

```text
hit = true
fresh_hit = true
sunk = false
```

That is more than opening one bit: it demonstrates private lookup, private repeated-shot protection, private state update, derived status, and an explicit reveal boundary.

## 7. Running the app locally

From the repository root:

```bash
cargo test -p n-party-battleship-tutorial
cargo run -p n-party-battleship-tutorial --bin battleship_client -- attacker alice 2
cargo run -p n-party-battleship-tutorial --bin battleship_client -- target bob 0,1,1,0 0,0,0,0 2
cargo run -p n-party-battleship-tutorial
cargo run -p n-party-battleship-tutorial -- alice 2 bob 0,1,1,0,0,0 0,0,0,0,0,0
```

Then run the Stoffel project:

```bash
cd tutorials/03-n-party-battleship
stoffel status --verbose
stoffel check
stoffel build
stoffel run --client-input 0=2 --client-input 1=0,1,1,0,0,0,0,0,2 --timeout-secs 600
```

Expected output:

```text
110
```

## 8. Tests

Rust tests cover trusted-referee board visibility, private-result reveal policy, hit/miss, eliminated, and winner behavior. The Stoffel run checks the private state-transition core.

## 9. What this teaches about privacy-first programming

### Mental model switch

From:

```text
The server is an omniscient referee.
```

To:

```text
The app is a private state machine that reveals only authorized outputs.
```

The app does not need one global plaintext game state that every service can inspect. It needs private state transitions plus explicit authorized views. In developer terms: each transition should say which result is opened, who receives it, and which private state remains behind the reveal boundary.

You should now be able to look at a stateful app and ask which state is public liveness information, which state is private game strategy, and which recipients are allowed to learn each derived result after a transition.

## 10. Limitations and production considerations

- The checked-in CLI walkthrough uses a 2x2 board for readability. The Stoffel helper and Rust SDK app path support a public-length board for a single private transition, but this is still not a persistent multiplayer service.
- A production game needs authenticated turns, invalid-shot policy, disconnect handling, anti-collusion rules, replay/audit design, state persistence, and output routing to specific clients.
- Scalable private coordinate lookup may need more advanced data structures, but a fixed-size linear scan is the clearest tutorial implementation.
