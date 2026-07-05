# Mental model: Private Lottery

## Normal app question

What entries do we store, and how does the server pick a winner?

## Privacy-first question

What fact is allowed to become known?

Answer: the winning participant index after the draw.

Call that the authorized output: the computed fact the app is allowed to open to the app and participants. It is not a legal approval step. It is the reveal boundary for this feature.

## MPC question

Which private state should the computation use, and what should it open?

Answer: each participant client contributes its private eligibility bit; `main()` uses `ClientStore.get_number_input_clients()` to load however many input clients the run supplied, then the computation uses those bits plus MPC-generated random tickets and opens only the winning index to the app-facing result path.

## Switch

From:

```text
The server picks a winner.
```

To:

```text
The app computes a winner from private random tickets without trusting one server-controlled draw.
```

## Why the board stays private

The operator learns the participant slots and final winner. The operator does not learn private random tickets, private comparisons, or eligibility bits directly. That prevents the service provider from rerunning the draw after seeing an inconvenient ticket table, changing eligibility after the fact to favor a preferred account, or storing a support/analytics transcript that explains every participant's loss.

Other participants learn the announced winner, not each participant's eligibility bit or ticket value. That prevents recipients from ranking non-winners by ticket value, identifying who was eligible but lost, or pressuring someone who entered a scarce or sensitive allocation. Privacy does not make the winner secret; it minimizes the extra board facts that would let operators or recipients target, profile, dispute, or embarrass other participants.
