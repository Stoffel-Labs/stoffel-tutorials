# MPC building blocks used in the Stoffel tutorials

This note summarizes the generic MPC techniques used to avoid placeholder tutorial code. It is practical background for the fixed-size examples in this repo, not a formal security proof. The tutorial code uses ordinary `+`, `-`, and `*` operators for share arithmetic where possible, and keeps reusable helper circuits in separate `.stfl` modules for the matchmaking and Battleship examples.

## Sources and protocol families consulted

- BGW / arithmetic secret sharing: Ben-Or, Goldwasser, and Wigderson, 1988.
- GMW / Boolean-circuit MPC: Goldreich, Micali, and Wigderson, 1987.
- Beaver triples and arithmetic-circuit MPC: Beaver, 1991; SPDZ-family systems.
- Secure comparison work including Nishide-Ohta and Catrina-de Hoogh style comparison primitives.
- Practical MPC framework patterns from MP-SPDZ / ABY-style mixed arithmetic and boolean circuits.
- Private stable matching literature and the generic approach of compiling fixed-round Gale-Shapley/deferred acceptance into a data-oblivious circuit.
- Secure game-state patterns: hidden state, oblivious lookup, private update, and explicit output/reveal policy.
- Current Stoffel docs, developer skills, and examples including `mpc_secure_comparison`, `mpc_select_minmax`, `mpc_first_price_auction`, and `mpc_oblivious_read`.

## Shared primitives

### Secret bits

The tutorials represent private booleans as secret integer shares constrained to `0` or `1`.

Arithmetic identities used:

```text
not(a) = 1 - a
and(a, b) = a * b
xor(a, b) = a + b - 2ab
or(a, b) = a + b - ab
```

These appear in `tutorials/02-private-matchmaking/src/private_matching_helpers.stfl` and `tutorials/03-n-party-battleship/src/mpc_helpers.stfl`. They let the program update state without branching on a private condition.

### Oblivious select

For a secret bit `c`, `select(c, a, b)` returns `a` when `c = 1` and `b` when `c = 0`:

```text
select(c, a, b) = b + c * (a - b)
```

This is the main replacement for `if secret_condition { ... }`.

### Less-than and equality

For bounded integers, the tutorials use the same comparison family as the current Stoffel examples: mask the comparison target with random secret bits, open only the masked value, and recover the comparison bit through a borrow chain. The opened value is randomized; the raw operands and comparison bit remain secret until explicitly opened by the application.

Equality is built as:

```text
eq(a, b) = not(a < b) * not(b < a)
```

The examples use small bit lengths and small statistical parameters so local tutorial runs are fast. Production systems should choose parameters appropriate to their security target.

### Oblivious lookup

For a fixed-size array and secret index:

```text
result = sum_i eq(index, i) * array[i]
```

Every element is touched, so the access pattern does not reveal the index. This is used in Battleship to read the target board cell and previous-hit state.

## Tutorial-specific use

### Private Lottery

Needed primitive: private winner selection from MPC-generated randomness.

Implementation choice:

- Generate bounded private tickets with `Share.random_int(8)`.
- Add a public max-score penalty for ineligible participants using a private eligibility bit.
- Use private less-than and oblivious select to compute an argmin over three tickets.
- Reveal only the winning participant index.

What is revealed:

- Winner index.

What remains hidden:

- Random tickets.
- Private eligibility bits, except what the winner output may imply.
- Intermediate comparison results.

Limitation:

- The tutorial uses deterministic first-minimum tie-breaking. Exact uniform tie-breaking among equal tickets would require an additional tie-counting/sampling protocol.

### Private Dating / Gale-Shapley

Needed primitive: private stable matching for a small fixed participant set where rankings are derived from private one-hot feature and preference vectors rather than submitted as direct rankings over named daters.

Implementation choice:

- Use a generalized n-by-n Gale-Shapley/deferred-acceptance circuit with public `n` and public fixed rounds.
- Encode receiver IDs as `0..n-1`.
- Represent each dater with two private one-hot vectors: the dater's own feature vector and their preferred feature vector.
- Compute pairwise compatibility as a private dot product between one dater's preference vector and the other dater's feature vector.
- Derive private first-choice rankings from those scores with a public tie-breaker.
- Run fixed public proposal rounds and conflict resolution as secret-bit arithmetic.
- Reveal the final matching encoded as n receiver-index digits for the local demo.
- Keep secret-bit gates in `private_matching_helpers.stfl`, feature scoring / stable matching in `feature_stable_matching.stfl`, and app-specific input loading in `main.stfl`.

For public `n`, this is a complete fixed-round Gale-Shapley computation: every free proposer privately chooses the highest-ranked receiver they have not yet proposed to, each receiver privately chooses among its held proposer and new proposals, and all proposal/hold state updates use secret selectors.

What is revealed:

- The final matching.

What remains hidden:

- Raw feature vectors.
- Raw preference vectors.
- Pairwise compatibility scores.
- Derived rankings.
- Whether there was a conflict.
- Which receiver rejected which proposer, except as implied by the final matching.

Limitation:

- The tutorial demonstrates `n=3` for readability. Larger `n` uses the same public-loop structure but grows the circuit quickly.

### N-party Battleship

Needed primitive: private board lookup and private state update.

Implementation choice:

- Flatten a 2x2 board into four private board cells.
- Keep a four-cell private hit mask and private remaining-ship count.
- Use oblivious lookup to read `board[shot_index]` and `hit_mask[shot_index]` without revealing the coordinate.
- Compute `fresh_hit = hit * not(already_hit)`.
- Compute an updated private hit mask for every cell with equality-to-index and `or`.
- Compute private `remaining_after` and private `sunk` status.
- Reveal only `hit`, `fresh_hit`, and `sunk` encoded for the tutorial command.
- Keep comparison, equality, bit gates, and oblivious lookup in `mpc_helpers.stfl`, with the Battleship state transition in `main.stfl`.

What is revealed:

- In the sample command, hit/fresh-hit/sunk because that is the chosen reveal policy for the local run.

What remains hidden:

- The full board.
- Unshot ship positions.
- Previous hit mask, except what the output implies.
- The private shot index if the product chooses a private-coordinate policy.

Limitation:

- This is one private transition, not a persistent multiplayer server. The Rust tutorial models reveal policies and winner/elimination behavior around that transition.

## Why these are tutorial-sized protocols

The examples intentionally use fixed sizes. Fixed bounds avoid data-dependent loop counts and make every branch visible in code as arithmetic over secret shares. That is the right tradeoff for developer education: readers can see the privacy boundary without needing ORAM, large circuits, or a production stable-matching system.
