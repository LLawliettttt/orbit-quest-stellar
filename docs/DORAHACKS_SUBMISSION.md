# DoraHacks submission pack — Stellar Hacks: Full Orbit

Deadline: 29 Dec 2026 20:00 UTC (30 Dec 03:00 WIB).
Submit at: https://dorahacks.io/hackathon/stellar-hacks-full-orbit/detail
(Ilham submits himself with DoraHacks account ilhamsyidiq4.)

Copy-paste fields below. Plain text, no markdown bold.

---

Project name:
OrbitQuest

Tagline:
Escrowed micro-bounties on Stellar — post a quest, lock XLM in a Soroban contract, pay the hunter on approval.

Description:
OrbitQuest is a micro-bounty board where the money is locked on-chain before anyone starts working. A poster creates a quest and the reward in XLM moves into the Soroban contract's escrow in the same transaction. A hunter claims the quest (first claim wins, posters cannot claim their own quest), does the work off-chain, and the poster approves to release the escrow directly to the hunter's wallet. If nobody claims, or a claim goes stale past the deadline, the poster cancels and gets the escrow back. Per-hunter stats (quests completed, XLM earned) are stored on-chain as a public leaderboard.

Why Stellar: bounties are small and global. Stellar settles in seconds for a fraction of a cent, and the native asset's Soroban Asset Contract lets the escrow hold real XLM with no wrapped token or bridge. A hunter in Jakarta and a poster anywhere else meet in one contract.

What is live: the contract is deployed on Stellar testnet and a full lifecycle already ran end to end — quest created with 5 XLM escrow, claimed by a second account, approved, and paid out. Three more quests are open on the board now. Six unit tests cover the lifecycle plus rejection paths (double-claim, self-claim, early cancel, invalid reward, past deadline).

Contract ID (testnet):
CARA4RRY5H3H64Y66UNYUNYU4MLE2ISOGI3VHOH2DKPOD75VFKQWHIXK

Deploy transaction:
a883324a9d56900f85475899270702a577b6e424aae9a5de7883a7dfc60a63a8

Payout transaction (quest #1, 5 XLM to hunter):
40ffd18b8fda80ffa9820139fba4a0cb74f5e1dc48c4708a0182e5d1a58612a4

Explorer:
https://stellar.expert/explorer/testnet/contract/CARA4RRY5H3H64Y66UNYUNYU4MLE2ISOGI3VHOH2DKPOD75VFKQWHIXK

GitHub repo:
https://github.com/LLawliettttt/orbit-quest-stellar

Tech stack:
Rust, soroban-sdk 29, Stellar testnet, native XLM Soroban Asset Contract, JavaScript deploy/demo scripts with @stellar/stellar-sdk.

How to verify in 2 minutes:
1. Open the explorer link and check the contract plus its invoke transactions.
2. Clone the repo and run cargo test (6 tests).
3. Run stellar contract build, then scripts/deploy-demo.mjs to redeploy and replay create, claim, approve on testnet with your own friendbot-funded accounts.
