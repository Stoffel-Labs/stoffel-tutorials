# Glossary

| Term | Meaning in these tutorials |
| --- | --- |
| Private input | A value supplied for computation without centralizing plaintext state in the application backend. |
| Public input | A value everyone is allowed to know before the computation starts, such as the participant set, algorithm choice, or turn order. |
| Authorized output | A computed fact the app is allowed to reveal to a specific party at a specific time. In code, this is the opened result or client-routed output. |
| Opened result | A private computation result that the Stoffel program explicitly reveals or sends to an authorized recipient. |
| Reveal boundary | The line between private inputs/intermediate state and the facts the program opens. The reveal boundary should be designed before deciding what the backend stores. |
| Leakage policy | The explicit list of facts that may become known as a consequence of running the feature. Outputs are leakage too. |
| Private state transition | An update to application state performed over private data, where only the authorized view of the update is revealed. |
| Trusted referee removal | Replacing an omniscient server or operator with a computation that reveals the agreed result without exposing the underlying private state. |
| Coordinator | The service that helps run or route a computation. In a privacy-first design it should not become a god-view holder of plaintext private state. |

Avoid treating “policy-approved result” as a legal or compliance phrase. In this tutorial series it simply means an authorized output: a fact the app design says may become known. Prefer “authorized output,” “opened result,” or “result the app is allowed to reveal” in tutorial prose.
