#![cfg(test)]

use super::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token, Address, Env, String,
};

struct Fixture {
    env: Env,
    client: OrbitQuestClient<'static>,
    token_client: token::Client<'static>,
    poster: Address,
    hunter: Address,
}

fn setup() -> Fixture {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().with_mut(|l| l.timestamp = 1_000_000);

    let admin = Address::generate(&env);
    let sac = env.register_stellar_asset_contract_v2(admin.clone());
    let token_client = token::Client::new(&env, &sac.address());
    let token_admin = token::StellarAssetClient::new(&env, &sac.address());

    let poster = Address::generate(&env);
    let hunter = Address::generate(&env);
    token_admin.mint(&poster, &1_000_000_000);

    let contract_id = env.register(OrbitQuest, ());
    let client = OrbitQuestClient::new(&env, &contract_id);
    client.init(&sac.address());

    Fixture {
        env,
        client,
        token_client,
        poster,
        hunter,
    }
}

#[test]
fn full_quest_lifecycle_pays_hunter() {
    let f = setup();
    let reward = 50_000_000i128; // 5 XLM in stroops
    let id = f.client.create_quest(
        &f.poster,
        &String::from_str(&f.env, "Design a logo"),
        &reward,
        &2_000_000,
    );
    assert_eq!(id, 1);
    assert_eq!(f.token_client.balance(&f.poster), 950_000_000);

    f.client.claim(&id, &f.hunter);
    let quest = f.client.get_quest(&id);
    assert_eq!(quest.status, STATUS_CLAIMED);
    assert_eq!(quest.hunter, Some(f.hunter.clone()));

    f.client.approve(&id);
    assert_eq!(f.token_client.balance(&f.hunter), reward);
    assert_eq!(f.client.get_quest(&id).status, STATUS_PAID);

    let stats = f.client.stats_of(&f.hunter);
    assert_eq!(stats.completed, 1);
    assert_eq!(stats.earned, reward);
    assert_eq!(f.client.stats_of(&f.poster).posted, 1);
}

#[test]
fn cancel_open_quest_refunds_poster() {
    let f = setup();
    let id = f.client.create_quest(
        &f.poster,
        &String::from_str(&f.env, "Write docs"),
        &10_000_000,
        &2_000_000,
    );
    f.client.cancel(&id);
    assert_eq!(f.token_client.balance(&f.poster), 1_000_000_000);
    assert_eq!(f.client.get_quest(&id).status, STATUS_CANCELLED);
}

#[test]
fn claimed_quest_cannot_cancel_before_deadline() {
    let f = setup();
    let id = f.client.create_quest(
        &f.poster,
        &String::from_str(&f.env, "Fix a bug"),
        &10_000_000,
        &2_000_000,
    );
    f.client.claim(&id, &f.hunter);
    assert_eq!(
        f.client.try_cancel(&id),
        Err(Ok(Error::NotCancellable))
    );
    // After the deadline the poster can reclaim a stale claim.
    f.env.ledger().with_mut(|l| l.timestamp = 2_000_001);
    f.client.cancel(&id);
    assert_eq!(f.token_client.balance(&f.poster), 1_000_000_000);
}

#[test]
fn poster_cannot_claim_own_quest() {
    let f = setup();
    let id = f.client.create_quest(
        &f.poster,
        &String::from_str(&f.env, "Self deal"),
        &10_000_000,
        &2_000_000,
    );
    assert_eq!(
        f.client.try_claim(&id, &f.poster),
        Err(Ok(Error::PosterCannotClaim))
    );
}

#[test]
fn double_claim_is_rejected() {
    let f = setup();
    let id = f.client.create_quest(
        &f.poster,
        &String::from_str(&f.env, "Race"),
        &10_000_000,
        &2_000_000,
    );
    f.client.claim(&id, &f.hunter);
    let other = Address::generate(&f.env);
    assert_eq!(
        f.client.try_claim(&id, &other),
        Err(Ok(Error::QuestNotOpen))
    );
}

#[test]
fn invalid_inputs_are_rejected() {
    let f = setup();
    assert_eq!(
        f.client.try_create_quest(
            &f.poster,
            &String::from_str(&f.env, "Free"),
            &0,
            &2_000_000,
        ),
        Err(Ok(Error::InvalidReward))
    );
    assert_eq!(
        f.client.try_create_quest(
            &f.poster,
            &String::from_str(&f.env, "Past"),
            &10_000_000,
            &999_999,
        ),
        Err(Ok(Error::DeadlineInPast))
    );
    assert_eq!(
        f.client.try_get_quest(&99),
        Err(Ok(Error::QuestNotFound))
    );
}
