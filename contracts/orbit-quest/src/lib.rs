#![no_std]
//! OrbitQuest — escrowed micro-bounties on Stellar.
//!
//! A poster locks XLM (the native Stellar asset, via its Soroban Asset
//! Contract) into this contract when creating a quest. A hunter claims the
//! quest, does the work off-chain, and the poster approves to release the
//! escrow straight to the hunter's wallet. If nobody claims before the
//! deadline — or a claim goes stale past the deadline — the poster can
//! cancel and get the escrow back. Every step is on-chain and verifiable,
//! and per-hunter stats (quests completed, XLM earned) form a public
//! leaderboard.
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, token, Address, Env, String,
};

pub const STATUS_OPEN: u32 = 0;
pub const STATUS_CLAIMED: u32 = 1;
pub const STATUS_PAID: u32 = 2;
pub const STATUS_CANCELLED: u32 = 3;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    NotInitialized = 1,
    AlreadyInitialized = 2,
    QuestNotFound = 3,
    InvalidReward = 4,
    DeadlineInPast = 5,
    QuestNotOpen = 6,
    QuestNotClaimed = 7,
    NotPoster = 8,
    PosterCannotClaim = 9,
    QuestExpired = 10,
    NotCancellable = 11,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Quest {
    pub poster: Address,
    pub hunter: Option<Address>,
    pub title: String,
    pub reward: i128,
    pub deadline: u64,
    pub status: u32,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Stats {
    pub posted: u64,
    pub completed: u64,
    pub earned: i128,
}

#[contracttype]
pub enum DataKey {
    Token,
    Count,
    Quest(u64),
    Stats(Address),
}

#[contract]
pub struct OrbitQuest;

#[contractimpl]
impl OrbitQuest {
    /// One-time setup: which token escrow is denominated in
    /// (the native XLM SAC address on the target network).
    pub fn init(env: Env, token: Address) -> Result<(), Error> {
        if env.storage().instance().has(&DataKey::Token) {
            return Err(Error::AlreadyInitialized);
        }
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage().instance().set(&DataKey::Count, &0u64);
        Ok(())
    }

    pub fn token(env: Env) -> Result<Address, Error> {
        env.storage()
            .instance()
            .get(&DataKey::Token)
            .ok_or(Error::NotInitialized)
    }

    pub fn quest_count(env: Env) -> u64 {
        env.storage().instance().get(&DataKey::Count).unwrap_or(0)
    }

    /// Create a quest and lock `reward` (in stroops) into escrow.
    pub fn create_quest(
        env: Env,
        poster: Address,
        title: String,
        reward: i128,
        deadline: u64,
    ) -> Result<u64, Error> {
        poster.require_auth();
        if reward <= 0 {
            return Err(Error::InvalidReward);
        }
        if deadline <= env.ledger().timestamp() {
            return Err(Error::DeadlineInPast);
        }
        let token = Self::token(env.clone())?;
        token::Client::new(&env, &token).transfer(
            &poster,
            &env.current_contract_address(),
            &reward,
        );

        let id = Self::quest_count(env.clone()) + 1;
        let quest = Quest {
            poster: poster.clone(),
            hunter: None,
            title,
            reward,
            deadline,
            status: STATUS_OPEN,
        };
        env.storage().persistent().set(&DataKey::Quest(id), &quest);
        env.storage().instance().set(&DataKey::Count, &id);

        let mut stats = Self::stats_of(env.clone(), poster.clone());
        stats.posted += 1;
        env.storage()
            .persistent()
            .set(&DataKey::Stats(poster), &stats);

        env.events().publish(("quest_created", id), reward);
        Ok(id)
    }

    /// Claim an open quest. First hunter wins the slot.
    pub fn claim(env: Env, quest_id: u64, hunter: Address) -> Result<(), Error> {
        hunter.require_auth();
        let mut quest = Self::get_quest(env.clone(), quest_id)?;
        if quest.status != STATUS_OPEN {
            return Err(Error::QuestNotOpen);
        }
        if env.ledger().timestamp() > quest.deadline {
            return Err(Error::QuestExpired);
        }
        if hunter == quest.poster {
            return Err(Error::PosterCannotClaim);
        }
        quest.hunter = Some(hunter.clone());
        quest.status = STATUS_CLAIMED;
        env.storage()
            .persistent()
            .set(&DataKey::Quest(quest_id), &quest);
        env.events().publish(("quest_claimed", quest_id), hunter);
        Ok(())
    }

    /// Poster approves the hunter's work: escrow is released to the hunter.
    pub fn approve(env: Env, quest_id: u64) -> Result<(), Error> {
        let mut quest = Self::get_quest(env.clone(), quest_id)?;
        quest.poster.require_auth();
        if quest.status != STATUS_CLAIMED {
            return Err(Error::QuestNotClaimed);
        }
        let hunter = quest.hunter.clone().unwrap();
        let token = Self::token(env.clone())?;
        token::Client::new(&env, &token).transfer(
            &env.current_contract_address(),
            &hunter,
            &quest.reward,
        );
        quest.status = STATUS_PAID;
        env.storage()
            .persistent()
            .set(&DataKey::Quest(quest_id), &quest);

        let mut stats = Self::stats_of(env.clone(), hunter.clone());
        stats.completed += 1;
        stats.earned += quest.reward;
        env.storage()
            .persistent()
            .set(&DataKey::Stats(hunter), &stats);

        env.events()
            .publish(("quest_paid", quest_id), quest.reward);
        Ok(())
    }

    /// Poster cancels and reclaims the escrow. Allowed while the quest is
    /// still open, or after the deadline if a claim never got approved.
    pub fn cancel(env: Env, quest_id: u64) -> Result<(), Error> {
        let mut quest = Self::get_quest(env.clone(), quest_id)?;
        quest.poster.require_auth();
        let expired = env.ledger().timestamp() > quest.deadline;
        let cancellable =
            quest.status == STATUS_OPEN || (quest.status == STATUS_CLAIMED && expired);
        if !cancellable {
            return Err(Error::NotCancellable);
        }
        let token = Self::token(env.clone())?;
        token::Client::new(&env, &token).transfer(
            &env.current_contract_address(),
            &quest.poster,
            &quest.reward,
        );
        quest.status = STATUS_CANCELLED;
        env.storage()
            .persistent()
            .set(&DataKey::Quest(quest_id), &quest);
        env.events()
            .publish(("quest_cancelled", quest_id), quest.reward);
        Ok(())
    }

    pub fn get_quest(env: Env, quest_id: u64) -> Result<Quest, Error> {
        env.storage()
            .persistent()
            .get(&DataKey::Quest(quest_id))
            .ok_or(Error::QuestNotFound)
    }

    pub fn stats_of(env: Env, who: Address) -> Stats {
        env.storage()
            .persistent()
            .get(&DataKey::Stats(who))
            .unwrap_or(Stats {
                posted: 0,
                completed: 0,
                earned: 0,
            })
    }
}

mod test;
