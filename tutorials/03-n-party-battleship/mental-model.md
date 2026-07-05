# Mental model: N-party MPC Battleship

## Normal app question

How does the server store every board, validate every shot, and return hit/miss?

## Privacy-first question

Who is allowed to learn which facts after each shot?

Answer: it depends on the reveal policy. The app must choose whether coordinates, hit/miss results, sunk status, and logs are public, private to attacker/target, or delayed.

## MPC question

Can each shot be represented as a private state transition?

Answer: yes. The attacker client contributes the private shot index, the target client contributes private board cells, hit mask, and remaining health, and the transition opens only the shot facts the game rules allow for specific recipients.

“Authorized output” means the hit/miss, sunk, eliminated, or winner fact the app is allowed to reveal to a named recipient at a named time. It does not mean the full board state becomes public. Bob's unshot board cells stay hidden from Alice, other players, spectators, operators, support tools, and analytics jobs unless the game explicitly allows a later review.

## Switch

From:

```text
The server is an omniscient referee.
```

To:

```text
The app is a private state machine that reveals only authorized outputs.
```

## Why the board state stays private

The operator may coordinate public liveness state such as turn order and target player. The operator should not have plaintext access to every board, hit mask, unshot ship location, or private coordinate unless the reveal policy allows it. That prevents an admin view from leaking Bob's unshot ships, an operator from coaching a favored player, a support snapshot from revealing more than the game rules allow, or analytics from learning live strategy from hidden hit masks and remaining health.

Bystanders, spectators, and eliminated players also should not receive the full board. Depending on the reveal policy, they may need to know that Alice shot Bob, that Bob was eliminated, or that the game ended. They do not need the coordinate, hit mask, unshot cells, or remaining health unless the product deliberately reveals those facts. Privacy does not hide all game progress; it minimizes the extra state that would let non-recipients reconstruct strategy or spoil the game.
