# Private Lottery Reveal Boundary

## 1. What we are building

A focused tutorial for the reveal-boundary mental model: the normal app still owns ordinary product concerns such as signups and display names, but the draw itself is moved into Stoffel.

Use this after the private matchmaking app when you want a smaller example of authorized outputs. We are not making the whole application private. We are replacing one trusted-referee step: the server-controlled draw.

By the end, you should be able to:

- identify the exact draw fact the app is allowed to reveal;
- explain why the full ticket board should not be visible to the service provider or participants;
- move a server-controlled draw into a Stoffel program;
- run the Rust app path and the direct Stoffel CLI path;
- read the winner index as the authorized output.

The privacy problem is concrete: a plaintext ticket board lets the provider rerun a draw, lets support or analytics profile eligible losers, and lets participants rank or pressure non-winners. The private version still announces the winner, but it keeps ticket values, losing order, comparison trace, and non-winning eligibility bits out of routine product surfaces.

## 2. The normal app version

The trusted-server Rust version lives in `normal/lottery.rs`.

```bash
cargo test -p private-lottery-tutorial
```

In the normal version the backend receives entries, owns the random seed/draw path, and returns the winner. Even if the server is honest, users have to trust that the draw was not rerun or biased. If the provider can see the full draw board before publishing, it can rerun the draw until a preferred account wins, adjust eligibility after seeing an inconvenient winner, or export a transcript that shows who qualified, who lost, and how close each person came to winning.

## 3. What the trusted server learns

The normal backend learns:

- every participant and ticket identifier;
- who was eligible;
- the random seed or random call used for the draw;
- every intermediate value needed to choose the winner;
- the final winner.

That is more knowledge than the product needs. The product needs the winner. It does not need one operator-controlled service to own the draw, and it does not need support tools, analytics jobs, or incident exports to receive a board they can use to profile losers or identify entrants in a sensitive allocation.

## 4. The privacy-first redesign

The privacy-first design asks: what fact is allowed to become public?

For this tutorial, the authorized fact is:

```text
participant slot N won this draw
```

The private computation generates random tickets inside MPC, applies private eligibility bits, compares the private tickets, and reveals the winning index to the app so it can announce the winner.

Call the winner index the **authorized output** or **opened result**. This is not a legal approval step. It is the explicit reveal boundary: the Stoffel program may open the winner index to the app and participants, but it should not open private eligibility bits, private random tickets, or the comparison trace to the app operator, other participants, support tools, analytics jobs, or logs.

## 5. Private inputs, public inputs, and authorized outputs

| Data / fact | Private? | Public? | Revealed to whom? | When? | Why? |
| --- | --- | --- | --- | --- | --- |
| Participant slots | No | Yes | Everyone in the lottery | Before draw | Needed to map index to display name |
| Eligibility bit per slot | Yes in tutorial | Not directly | The participant knows their own input; the computation does not reveal it to the operator, other participants, support tools, analytics jobs, or logs | Never directly | Keeps eligibility out of support, analytics, logs, and other participants' views so non-winners cannot be profiled or pressured |
| MPC-generated random ticket | Yes | No | Not revealed to the operator, participants, support tools, analytics jobs, or logs | Never | Prevents provider reruns, loser ranking, and ticket-board exports |
| Ticket comparisons | Yes | No | Not revealed to the operator, participants, support tools, analytics jobs, or logs | Never | Keeps losing order and close-loss explanations out of support, analytics, and participant views |
| Winner index | No after reveal | Yes | App and participants | After draw | Authorized output |

## Operator knowledge

The app operator learns the participant set and the final winner. The app operator does not learn the random tickets, the comparison bits, or private eligibility inputs directly. That prevents the operator from using the board to rerun the draw, explain every loss in a support note, or turn eligibility into a marketing/moderation signal. Other participants learn the announced winner but not each participant's eligibility bit or ticket value, so they cannot rank losers by ticket value, identify who was eligible but lost, or pressure someone for entering a scarce or sensitive allocation. The winner output can still imply something: if only one participant was eligible and they win, eligibility may be inferred from surrounding product context. That is leakage policy, not magic privacy.

## Leakage policy

This tutorial intentionally reveals the winner index to the app and participants. It does not reveal the random tickets or private comparison trace to the operator, other participants, support tools, analytics jobs, or logs. That means the app can announce a winner without giving the provider the data needed for post-hoc reruns, without giving analytics a loser-ranking table, and without giving participants a transcript that exposes other people's eligibility. It does not claim that all surrounding application facts are hidden; signups, deadlines, and public participant slots remain ordinary app data.

## 6. The Stoffel/MPC implementation

Code map:

- `normal/lottery.rs`: trusted-server baseline that shows what the backend can see.
- `private/lottery.rs`: Rust model of the privacy boundary and authorized output shape.
- `src/main.stfl`: private draw computation and dynamic client-slot input loading.
- `src/client.rs`: participant-side payload code for the private eligibility bit.
- `src/app.rs`: Rust SDK integration that compiles, runs, and maps the winner index back to participants.
- `tests/`: checks for normal visibility, authorized output shape, and app behavior.

`src/main.stfl` implements the draw:

1. Read one private eligibility bit per participant client slot.
2. Generate one private random ticket per participant with `Share.random_int(8)`.
3. Give ineligible slots a public max-score penalty without opening eligibility.
4. Use a StoffelLang `less_than` helper based on the current secure-comparison examples.
5. Use ordinary `+`, `-`, and `*` operators on `secret int64` / `Share` values, with explicit `Share` constructors only where the program needs randomness, constants, retagging, or reveal points.
6. Use `select(cond, a, b) = b + cond * (a - b)` to update the private best ticket and private best index.
7. Open only the winning index to the app-facing result path.

The helper code is intentionally included in the tutorial instead of hidden behind a convenience API so developers can see how private comparison and private selection replace server-side branching.

The Rust app path is not a command printer. `src/main.stfl` now exposes a general `private_lottery_winner_index(eligibilities)` helper that draws one private ticket per element in the public-length eligibility list. `src/client.rs` defines participant client software: each `ParticipantClient` owns a client slot and contributes its private eligibility bit using SDK value types. `src/main.stfl` uses `ClientStore.get_number_input_clients()` to discover the public number of input clients for the run, then loops over client slots `0..n` and loads each private eligibility bit with `ClientStore.take_share(client_id, 0)`. `src/app.rs` defines `PrivateLotteryApp`, which compiles that same Stoffel source for any participant count, attaches each participant client's input with `with_client_input(client_slot, ...)`, validates the client input shape, runs the local MPC network through the SDK, and maps the returned winner index back to the public participant list. `src/main.rs` accepts any number of `id:slot:eligible` participant specs; if no specs are provided, it runs the documented sample cohort.

## 7. Running the app locally

From the repository root:

```bash
cargo test -p private-lottery-tutorial
cargo run -p private-lottery-tutorial --bin participant_client -- alice 0 true
cargo run -p private-lottery-tutorial --bin participant_client -- bob 1 true
cargo run -p private-lottery-tutorial --bin participant_client -- cara 2 true
cargo run -p private-lottery-tutorial
cargo run -p private-lottery-tutorial -- alice:0:true bob:1:true cara:2:true dan:3:true
```

Then run the Stoffel project:

```bash
cd tutorials/01-private-lottery
stoffel status --verbose
stoffel check
stoffel build
stoffel run --client-input 0=1 --client-input 1=1 --client-input 2=1 --timeout-secs 240
```

Expected output: a winner index in the public participant list. The result is intentionally random because the program generates private tickets inside MPC.

## 8. Tests

The Rust tests verify the normal trusted-server visibility and the authorized-output shape. They do not prove cryptographic security; the Stoffel run is the executable MPC smoke test.

## 9. What this teaches about privacy-first programming

### Mental model switch

From:

```text
The server picks a winner.
```

To:

```text
The app computes a winner without trusting one server-controlled draw.
```

The important shift is not that every piece of the app becomes private. The shift is that the sensitive component has a narrow reveal boundary and a deliberately small authorized output. In developer terms: the reveal boundary is the winner index. Everything else in the draw is input or intermediate state.

You should now be able to look at a trusted-server feature and ask which one component actually needs private computation, which fact is allowed to open, and which intermediate facts would create product risk if they reached operators, logs, analytics, or participants.

## 10. Limitations and production considerations

- The checked-in `src/main.stfl` contains the generalized n-ticket lottery helper and a dynamic input-loading entrypoint. It uses the StoffelLang `ClientStore.get_number_input_clients()` builtin to support any contiguous set of input client slots `0..n` supplied at runtime.
- Ties use deterministic first-minimum behavior. Exact uniform tie-breaking is a separate protocol.
- A production lottery needs authenticated participant slots, contribution deadlines, replay protection, auditability for the public participant set, and a written eligibility policy.
