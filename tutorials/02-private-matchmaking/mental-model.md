# Mental model: Private Feature-Based Matchmaking

## Normal app question

How do we store dater profiles, preferences, scores, derived rankings, and then run Gale-Shapley on the backend?

## Privacy-first question

Which feature and preference facts are allowed to become known?

Answer: the final match is allowed to be revealed to named recipients: usually the matched users, and sometimes the app service for routing. Raw one-hot feature vectors, raw one-hot preference vectors, derived compatibility scores, derived rankings, proposal conflicts, and rejection paths are not revealed to the operator, other users, support tools, analytics jobs, or logs.

Call the final match the authorized output: the fact the app is allowed to open or route to named recipients. The reveal boundary keeps the matching trace inside the computation.

## MPC question

Can the matching algorithm be compiled into a fixed private computation over a list of n proposers and n receivers?

Answer: yes. Each dater client contributes private one-hot feature and preference vectors for its client slot. `main()` uses `ClientStore.get_number_input_clients()` to derive the public cohort size, treats slots `0..n` as proposers and `n..2n` as receivers, derives feature-compatibility rankings, runs generalized n-by-n fixed-round Gale-Shapley logic, and opens only the final matching to the app-facing result path. The local tutorial run uses n=3, but the same checked-in Stoffel source supports any equal-size contiguous cohort.

## Switch

From:

```text
The server stores dating preferences and computes matches from plaintext profiles.
```

To:

```text
The app computes matches from private feature/preference vectors and routes only the match result to named recipients.
```

## Why the matching trace stays private

The operator learns the participant set and whatever final-match routing the product gives it. The operator does not learn raw feature vectors, raw preference vectors, derived scores, derived rankings, whether there was a conflict, or which private preference decided the conflict. That prevents the platform from turning the matching run into a preference dossier, a desirability ranking, an engagement segment, or a support explanation that reveals why someone was rejected.

Other users learn only their own routed match, not everyone else's vectors or rejection path. That prevents recipients from comparing hidden compatibility scores, inferring who rejected whom, or pressuring a non-match based on private rankings they were never supposed to receive. Privacy does not hide the match itself; it minimizes the extra trace data that would let operators or recipients profile, rank, or embarrass other users.
