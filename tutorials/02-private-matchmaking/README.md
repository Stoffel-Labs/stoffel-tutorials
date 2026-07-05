# Private Matchmaking App with Feature-Based Gale-Shapley

## 1. What we are building

A dating-style matcher with a product-shaped input model. This is the flagship app-shaped tutorial in the series: the app has a list of daters, and each dater has two one-hot vectors.

- `feature_one_hot`: what feature the dater has.
- `preference_one_hot`: what feature the dater wants in a match.

For the tutorial, there are two features:

```text
outdoors = [1, 0]
books    = [0, 1]
```

The normal Rust app derives candidate rankings from those feature/preference vectors and then runs Gale-Shapley. The Stoffel program uses the same generalized fixed-round algorithm for `n` proposers and `n` receivers, demonstrated with a 3x3 local run.

The app can still have public profiles, photos, bios, and discovery UX. The privacy-sensitive boundary is the matching algorithm because the feature/preference vectors used for matching are sensitive.

By the end, you should be able to:

- explain why encrypted storage is not enough when the backend decrypts vectors to match;
- identify which matching facts are private inputs, intermediate trace, and authorized output;
- describe how private scores and rankings feed a fixed-round Gale-Shapley circuit;
- run the Rust app path and direct Stoffel CLI path;
- explain what the final match still leaks and what it keeps out of operator and recipient views.

The privacy problem is concrete: a plaintext matching board lets the platform build preference dossiers, rank users by desirability, disclose rejection reasons in support tickets, and give recipients score or ranking traces they can use to pressure non-matches. The private version still routes matches, but it hides raw vectors, scores, derived rankings, and proposal/rejection paths.

## 2. The normal app version

`normal/matchmaking.rs` models app daters:

```rust
Dater {
    name,
    side,
    feature_one_hot,
    preference_one_hot,
}
```

The normal backend:

1. receives the dater list;
2. scores each candidate with a dot product between preference vector and candidate feature vector;
3. derives rankings from those scores;
4. runs Gale-Shapley over the derived rankings.

Run the Rust tests with:

```bash
cargo test -p private-matchmaking-tutorial
```

## 3. What the trusted server learns

The trusted backend learns every dater's feature vector, every preference vector, each derived score, the derived ranking lists, proposal/rejection paths, and the final match.

Database encryption at rest does not solve this if the backend decrypts vectors to score and match. Logs, admin tools, analytics jobs, support tools, and debugging snapshots can all become preference-disclosure paths. That creates concrete harms: the platform can label a user by private preferences they never put on their public profile, tune feeds or notifications around private rejection patterns, let support staff explain a rejection by revealing another user's preference, or export a score table that shows which users were least compatible with whom.

## 4. The privacy-first redesign

Public product data stays in the normal app. Private matching vectors enter the MPC boundary. The computation reveals the final match to the recipients the product names: usually the matched users, and sometimes the app service for routing. It hides the raw feature/preference vectors, derived scores, and intermediate proposal/rejection path from the platform operator, other users, support tools, analytics jobs, and logs. That prevents/minimizes the data needed to build preference dossiers, rank users by desirability, reveal why someone was rejected, or use non-match details for growth, moderation, or support workflows.

Call the final match the **authorized output**. That does not mean a compliance officer approved it or that every match fact is globally public. It means this is the result the app design allows to be opened or routed to named recipients. The reveal boundary is the line between that match result and the hidden matching trace.

For this tutorial:

```text
Alice, Bob, River, Casey, Devon, and Emery each provide private one-hot feature/preference vectors.
The MPC program derives rankings from feature compatibility scores.
The MPC program runs generalized n-by-n fixed-round Gale-Shapley matching logic.
The program reveals only the final matching to the app-facing result path.
```

## 5. Private inputs, public inputs, and authorized outputs

| Data / fact | Private? | Public? | Revealed to whom? | When? | Why? |
| --- | --- | --- | --- | --- | --- |
| Public profile data | No | Yes | App users | During browsing | Product-visible data |
| Participant set | No | Yes | Participants/platform | Before matching | Defines the round |
| Algorithm choice | No | Yes | Participants/platform | Before matching | Users should know the rule |
| Feature vector per dater | Yes in tutorial | No | The dater knows their own input; the computation does not reveal it to the operator, other users, support tools, analytics jobs, or logs | Never directly | Keeps private profile traits out of operator labels, analytics segments, and other users' views |
| Preference vector per dater | Yes | No | The dater knows their own input; the computation does not reveal it to the operator, other users, support tools, analytics jobs, or logs | Never directly | Prevents the platform or recipients from turning private preferences into targeting, support explanations, or pressure |
| Derived compatibility scores | Yes | No | Not revealed to the operator, users, support tools, analytics jobs, or logs | Never directly | Prevents desirability ranking and hidden score comparisons |
| Derived ranking lists | Yes | No | Not revealed to the operator, users, support tools, analytics jobs, or logs | Never directly | Prevents rejection-path disclosure and preference dossiers |
| Conflict/rejection path | Yes | No | Not revealed to the operator, users, support tools, analytics jobs, or logs | Never | Keeps proposal failures and tie-break decisions from becoming support, moderation, or analytics records |
| Final match | No after reveal | Yes to authorized recipients | Matched users and/or app service, depending product policy | After matching | Authorized output the product needs |

## Operator knowledge

The app operator learns the participant set, algorithm choice, and whatever final-match routing the product gives it. The operator does not learn the private feature vectors, preference vectors, derived scores, derived rankings, or whether the match required a rejection, except as may be inferred from the final result. That prevents the operator from turning a matching round into a preference dossier, an engagement segment, a desirability ranking, or a support explanation that exposes another user's private input. Other users learn only their own routed match, not everyone else's vectors or rejection path, so they cannot infer who rejected whom, compare private compatibility scores, or pressure a non-match based on the hidden ranking trace.

## Leakage policy

The final match leaks information. If Alice learns she matched with Emery, Alice learns something about the joint feature/preference profile and availability. The tutorial does not pretend otherwise. The policy is recipient-specific: reveal Alice's match to Alice, Emery's match to Emery, and any app-level routing result the product explicitly needs. Hide raw vectors, derived scores, derived rankings, and intermediate proposal history from the operator, other users, support tools, analytics jobs, and logs. That means the app can route matches without giving recipients a score table they can use to rank people, without giving support a rejection trace to disclose in tickets, and without giving analytics a per-user map of private preferences and non-matches.

## 6. The Stoffel/MPC implementation

Code map:

- `normal/matchmaking.rs`: trusted-server matcher that sees vectors, scores, rankings, and rejection path.
- `private/matchmaking.rs`: Rust model of recipient-specific match output.
- `src/private_matching_helpers.stfl`: reusable secret-bit gates.
- `src/feature_stable_matching.stfl`: private scoring, ranking, and generalized Gale-Shapley core.
- `src/main.stfl`: dynamic client-slot input loading and app-shaped entrypoint.
- `src/client.rs`: dater-side payload code for feature/preference vectors.
- `src/app.rs`: Rust SDK integration that validates cohorts, runs MPC, and maps encoded matches back to names.
- `tests/`: checks ranking derivation, matching behavior, normal platform visibility, and authorized per-user output.

The implementation is split across modules:

- `src/private_matching_helpers.stfl`: reusable secret-bit gates.
- `src/feature_stable_matching.stfl`: feature scoring and generalized n-by-n Gale-Shapley.
- `src/main.stfl`: app-shaped dynamic input loading for any equal-size proposer/receiver cohort supplied in contiguous client slots.

The sample dater list is:

| Dater | Side | Feature vector | Preference vector |
| --- | --- | --- | --- |
| Alice | proposer | outdoors `[1,0]` | wants outdoors `[1,0]` |
| Bob | proposer | books `[0,1]` | wants outdoors `[1,0]` |
| River | proposer | outdoors `[1,0]` | wants books `[0,1]` |
| Casey | receiver | outdoors `[1,0]` | wants books `[0,1]` |
| Devon | receiver | books `[0,1]` | wants outdoors `[1,0]` |
| Emery | receiver | outdoors `[1,0]` | wants outdoors `[1,0]` |

The Stoffel program computes:

1. Compatibility scores as private dot products: `preference_one_hot · candidate_feature_one_hot`.
2. Derived private rankings for all proposers and receivers.
3. Fixed public rounds of Gale-Shapley proposals from the derived rankings.
4. Private conflict resolution using receiver-derived preferences.
5. A compact public output: `100 * alice_match + 10 * bob_match + river_match`.

The generalized function is:

```text
stable_match_from_features(proposer_features, proposer_preferences, receiver_features, receiver_preferences, n, feature_count)
```

It runs `n` public rounds and uses secret one-hot matrices for sent proposals and receiver holds. No branch depends on a private score, ranking, proposal, or held match.

The Rust app path models how this sits inside a larger product. `src/main.stfl` uses `ClientStore.get_number_input_clients()` to discover the public number of input clients, treats slots `0..n` as proposers and slots `n..2n` as receivers, then uses a generic `client_vec(client_slot, start_index, feature_count)` helper and calls the generalized `stable_match_from_features(...)` routine. `src/client.rs` defines dater client software: each `DaterClient` owns a client slot and contributes its own private feature/preference vectors using SDK value types. `src/app.rs` defines `PrivateMatchmakingService`, `MatchmakingRound`, and `MatchmakingResult`. The service receives dater clients, partitions proposers and receivers, validates the contiguous slot layout expected by `src/main.stfl`, attaches each client's private payload with `with_client_input(client_slot, ...)`, compiles the same checked-in Stoffel source with the Rust SDK, validates client inputs, runs the local MPC network through the SDK, and decodes the public matching into app-level IDs. `src/main.rs` accepts any equal-size proposer/receiver cohort via `name:slot:side:feature_bits:preference_bits` specs; if no specs are provided, it runs the documented sample cohort.

For the sample input, Alice and Bob both prefer Casey's outdoors feature. Casey prefers Bob's books feature, so Bob holds Casey. Alice later proposes to Emery. River prefers Devon's books feature and holds Devon.

The output is `19`, which is the base-`n` encoding of receiver indices `[2, 0, 1]`, meaning:

```text
Alice -> Emery
Bob -> Casey
River -> Devon
```

The program does not reveal raw vectors, scores, derived rankings, the conflict bits, or receiver preference decisions to the operator, other users, support tools, analytics jobs, or logs. Those are intermediate facts behind the reveal boundary.

## 7. Running the app locally

From the repository root:

```bash
cargo test -p private-matchmaking-tutorial
cargo run -p private-matchmaking-tutorial --bin dater_client -- alice 0 proposer 1,0 1,0
cargo run -p private-matchmaking-tutorial --bin dater_client -- bob 1 proposer 0,1 1,0
cargo run -p private-matchmaking-tutorial --bin dater_client -- river 2 proposer 1,0 0,1
cargo run -p private-matchmaking-tutorial --bin dater_client -- casey 3 receiver 1,0 0,1
cargo run -p private-matchmaking-tutorial --bin dater_client -- devon 4 receiver 0,1 1,0
cargo run -p private-matchmaking-tutorial --bin dater_client -- emery 5 receiver 1,0 1,0
cargo run -p private-matchmaking-tutorial
cargo run -p private-matchmaking-tutorial -- alice:0:proposer:1,0:1,0 bob:1:proposer:0,1:1,0 casey:2:receiver:1,0:0,1 devon:3:receiver:0,1:1,0
```

Then run the Stoffel project:

```bash
cd tutorials/02-private-matchmaking
stoffel status --verbose
stoffel check
stoffel build
stoffel run src/main.stfl --client-input 0=1,0,1,0 --client-input 1=0,1,1,0 --client-input 2=1,0,0,1 --client-input 3=1,0,0,1 --client-input 4=0,1,1,0 --client-input 5=1,0,1,0 --timeout-secs 600
```

Expected output:

```text
19
```

## 8. Tests

The Rust tests cover rankings derived from feature vectors, Gale-Shapley over those derived rankings, what the normal platform can see, and authorized per-user output that excludes feature/preference vectors.

The direct Stoffel CLI run checks the private n-by-n feature-vector matching walkthrough with `n=3`. The same checked-in `src/main.stfl` also runs through the Rust SDK app path for the supplied cohort size, demonstrated by the 2x2 and 3x3 `cargo run` commands above.

## 9. What this teaches about privacy-first programming

### Mental model switch

From:

```text
The server stores dating preferences and computes matches from plaintext profiles.
```

To:

```text
The app computes matches from private feature/preference vectors and routes only the match result to named recipients.
```

The algorithm boundary moved. Privacy is not just a storage property. If the backend decrypts all matching features and preferences to compute, the platform still learns them. In developer terms: the authorized output is the match routed to named recipients; the reveal boundary keeps vectors, scores, rankings, and rejection paths inside the computation.

You should now be able to look at a sensitive backend algorithm and ask which values are needed only to compute, which result needs routing, and which intermediate trace would become profiling or pressure material if it reached operators, analytics, support, or other users.

## 10. Limitations and production considerations

- The matching circuit is generalized over public `n` and fixed tutorial `feature_count = 2`. The checked-in `src/main.stfl` derives `n` from `ClientStore.get_number_input_clients()`, so the same source supports any equal-size cohort whose proposer slots are `0..n` and receiver slots are `n..2n`.
- The tutorial uses one-hot feature/preference vectors. A production app might support multi-hot vectors, weights, filters, hard constraints, or richer embeddings, each with a different leakage policy.
- Larger `n x n` deployments run the same fixed public-round pattern but increase circuit size quickly; production apps should size rounds and feature dimensions deliberately.
- Production matching needs identity/authentication, abuse controls, ranking update policy, output routing, retry policy, and careful analysis of match/non-match leakage.
