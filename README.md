# OrbitQuest

Escrowed micro-bounties on Stellar. A poster locks XLM into a Soroban
contract when posting a quest; a hunter claims it, does the work, and the
poster approves to release the escrow straight to the hunter's wallet.
No platform custody, no payout delays, every step verifiable on-chain.

Built for **Stellar Hacks: Full Orbit** (Rise In), December 2026.

## Live on Stellar testnet

- Contract: `CARA4RRY5H3H64Y66UNYUNYU4MLE2ISOGI3VHOH2DKPOD75VFKQWHIXK`
- Deploy tx: `a883324a9d56900f85475899270702a577b6e424aae9a5de7883a7dfc60a63a8`
- Explorer: https://stellar.expert/explorer/testnet/contract/CARA4RRY5H3H64Y66UNYUNYU4MLE2ISOGI3VHOH2DKPOD75VFKQWHIXK
- Escrow token: native XLM via its Soroban Asset Contract
  (`CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC`)

A full lifecycle already ran on testnet: quest #1 "Design the OrbitQuest
logo" was created with 5 XLM escrow
(tx `eb53b7184a4976bb50ea079ea3f1041966818f33c19457c7a4e00af984753894`),
claimed by a hunter
(tx `3a35cdce990004e4d78014f59b83d2cdcfd682f4241f33782585b7fb1e151a5c`),
and approved, paying the hunter 5 XLM
(tx `40ffd18b8fda80ffa9820139fba4a0cb74f5e1dc48c4708a0182e5d1a58612a4`).
Quests #2–#4 are open on the board right now.

## How it works

| Function | Who | What |
| --- | --- | --- |
| `init(token)` | deployer | One-time setup: escrow token (native XLM SAC) |
| `create_quest(poster, title, reward, deadline)` | poster | Locks `reward` stroops in escrow, returns quest id |
| `claim(quest_id, hunter)` | hunter | First hunter wins the slot; poster cannot self-claim |
| `approve(quest_id)` | poster | Releases escrow to the hunter, updates leaderboard stats |
| `cancel(quest_id)` | poster | Refunds escrow while open, or after deadline if a claim went stale |
| `get_quest(quest_id)` / `quest_count()` / `stats_of(address)` | anyone | Public reads: quest state and per-hunter leaderboard |

Safety rules enforced on-chain: positive rewards only, deadlines must be
in the future, no double-claims, no cancelling a claimed quest before its
deadline, and only the poster can approve or cancel. Six unit tests cover
the lifecycle and the rejection paths.

## Run it

```sh
# unit tests (host-side)
cargo test

# build the WASM
stellar contract build

# deploy + full demo lifecycle on testnet (needs stellar-cli identities
# named orbit-poster and orbit-hunter, funded via friendbot)
cd scripts && npm install && node deploy-demo.mjs
```

## Layout

- `contracts/orbit-quest/src/lib.rs` — the Soroban contract
- `contracts/orbit-quest/src/test.rs` — unit tests
- `scripts/deploy-demo.mjs` — deploy + create/claim/approve demo
- `scripts/seed.mjs` — seed extra open quests
- `docs/DORAHACKS_SUBMISSION.md` — submission copy
