#![cfg(test)]
use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env, String};

// Minimal mock token for testing
#[contract]
pub struct MockToken;

#[contractimpl]
impl MockToken {
    pub fn transfer(e: Env, from: Address, to: Address, amount: i128) {
        from.require_auth();
        let key_from = MockDataKey::Bal(from.clone());
        let key_to = MockDataKey::Bal(to.clone());
        let bal_from: i128 = e.storage().persistent().get(&key_from).unwrap_or(0);
        let bal_to: i128 = e.storage().persistent().get(&key_to).unwrap_or(0);
        assert!(bal_from >= amount, "insufficient balance");
        e.storage().persistent().set(&key_from, &(bal_from - amount));
        e.storage().persistent().set(&key_to, &(bal_to + amount));
    }

    pub fn balance(e: Env, account: Address) -> i128 {
        e.storage().persistent().get(&MockDataKey::Bal(account)).unwrap_or(0)
    }

    pub fn mint(e: Env, to: Address, amount: i128) {
        let key = MockDataKey::Bal(to.clone());
        let bal: i128 = e.storage().persistent().get(&key).unwrap_or(0);
        e.storage().persistent().set(&key, &(bal + amount));
    }
}

#[derive(Clone)]
#[contracttype]
pub enum MockDataKey {
    Bal(Address),
}

// ---- Tests ----

#[test]
fn test_initialize() {
    let env = Env::default();
    env.mock_all_auths();
    let token_a = env.register(MockToken, ());
    let token_b = env.register(MockToken, ());
    let contract_id = env.register(SwapPool, ());
    let client = SwapPoolClient::new(&env, &contract_id);

    client.initialize(&token_a, &token_b);

    let (ra, rb) = client.get_reserves();
    assert_eq!(ra, 0);
    assert_eq!(rb, 0);
}

#[test]
#[should_panic(expected = "already initialized")]
fn test_double_init() {
    let env = Env::default();
    let token_a = env.register(MockToken, ());
    let token_b = env.register(MockToken, ());
    let contract_id = env.register(SwapPool, ());
    let client = SwapPoolClient::new(&env, &contract_id);

    client.initialize(&token_a, &token_b);
    client.initialize(&token_a, &token_b);
}

#[test]
fn test_add_liquidity() {
    let env = Env::default();
    env.mock_all_auths();
    let token_a = env.register(MockToken, ());
    let token_b = env.register(MockToken, ());
    let contract_id = env.register(SwapPool, ());
    let client = SwapPoolClient::new(&env, &contract_id);

    let user = Address::generate(&env);
    MockTokenClient::new(&env, &token_a).mint(&user, &10_000);
    MockTokenClient::new(&env, &token_b).mint(&user, &10_000);

    client.initialize(&token_a, &token_b);
    let shares = client.add_liquidity(&user, &1_000, &2_000);

    assert_eq!(shares, 1_000); // min(1000, 2000)
    let (ra, rb) = client.get_reserves();
    assert_eq!(ra, 1_000);
    assert_eq!(rb, 2_000);
    assert_eq!(client.get_lp_balance(&user), 1_000);
    assert_eq!(MockTokenClient::new(&env, &token_a).balance(&user), 9_000);
    assert_eq!(MockTokenClient::new(&env, &token_b).balance(&user), 8_000);
}

#[test]
fn test_swap_a_to_b() {
    let env = Env::default();
    env.mock_all_auths();
    let token_a = env.register(MockToken, ());
    let token_b = env.register(MockToken, ());
    let contract_id = env.register(SwapPool, ());
    let client = SwapPoolClient::new(&env, &contract_id);

    let user = Address::generate(&env);
    MockTokenClient::new(&env, &token_a).mint(&user, &10_000);
    MockTokenClient::new(&env, &token_b).mint(&user, &10_000);

    client.initialize(&token_a, &token_b);
    client.add_liquidity(&user, &1_000, &1_000);

    // Swap 100 A -> B
    // fee_adj = 100 * 997 = 99700
    // out = 99700 * 1000 / (1000*1000 + 99700) = 99700000 / 1099700 = 90
    let amount_out = client.swap(&user, &token_a, &100);
    assert_eq!(amount_out, 90);

    let (ra, rb) = client.get_reserves();
    assert_eq!(ra, 1_100);
    assert_eq!(rb, 910);
}

#[test]
fn test_swap_b_to_a() {
    let env = Env::default();
    env.mock_all_auths();
    let token_a = env.register(MockToken, ());
    let token_b = env.register(MockToken, ());
    let contract_id = env.register(SwapPool, ());
    let client = SwapPoolClient::new(&env, &contract_id);

    let user = Address::generate(&env);
    MockTokenClient::new(&env, &token_a).mint(&user, &10_000);
    MockTokenClient::new(&env, &token_b).mint(&user, &10_000);

    client.initialize(&token_a, &token_b);
    client.add_liquidity(&user, &1_000, &1_000);

    let amount_out = client.swap(&user, &token_b, &200);
    // fee_adj = 200 * 997 = 199400
    // out = 199400 * 1000 / (1000*1000 + 199400) = 199400000 / 1199400 = 166
    assert_eq!(amount_out, 166);

    let (ra, rb) = client.get_reserves();
    assert_eq!(ra, 834);
    assert_eq!(rb, 1_200);
}

#[test]
fn test_remove_liquidity() {
    let env = Env::default();
    env.mock_all_auths();
    let token_a = env.register(MockToken, ());
    let token_b = env.register(MockToken, ());
    let contract_id = env.register(SwapPool, ());
    let client = SwapPoolClient::new(&env, &contract_id);

    let user = Address::generate(&env);
    MockTokenClient::new(&env, &token_a).mint(&user, &10_000);
    MockTokenClient::new(&env, &token_b).mint(&user, &10_000);

    client.initialize(&token_a, &token_b);
    client.add_liquidity(&user, &1_000, &2_000);

    let (out_a, out_b) = client.remove_liquidity(&user, &500);
    assert_eq!(out_a, 500);
    assert_eq!(out_b, 1_000);

    assert_eq!(client.get_lp_balance(&user), 500);
    let (ra, rb) = client.get_reserves();
    assert_eq!(ra, 500);
    assert_eq!(rb, 1_000);
}

#[test]
fn test_get_price() {
    let env = Env::default();
    env.mock_all_auths();
    let token_a = env.register(MockToken, ());
    let token_b = env.register(MockToken, ());
    let contract_id = env.register(SwapPool, ());
    let client = SwapPoolClient::new(&env, &contract_id);

    let user = Address::generate(&env);
    MockTokenClient::new(&env, &token_a).mint(&user, &10_000);
    MockTokenClient::new(&env, &token_b).mint(&user, &10_000);

    client.initialize(&token_a, &token_b);
    client.add_liquidity(&user, &1_000, &2_000);

    // Price of A in terms of B = reserve_b / reserve_a = 2000/1000 = 2
    let price = client.get_price(&token_a);
    assert_eq!(price, 2_000_000_000); // 2 * 1_000_000 (scaled by 1e9)
}

#[test]
#[should_panic(expected = "amount must be positive")]
fn test_swap_zero_amount() {
    let env = Env::default();
    env.mock_all_auths();
    let token_a = env.register(MockToken, ());
    let token_b = env.register(MockToken, ());
    let contract_id = env.register(SwapPool, ());
    let client = SwapPoolClient::new(&env, &contract_id);

    let user = Address::generate(&env);
    client.initialize(&token_a, &token_b);
    client.swap(&user, &token_a, &0);
}

#[test]
#[should_panic(expected = "amounts must be positive")]
fn test_add_zero_liquidity() {
    let env = Env::default();
    env.mock_all_auths();
    let token_a = env.register(MockToken, ());
    let token_b = env.register(MockToken, ());
    let contract_id = env.register(SwapPool, ());
    let client = SwapPoolClient::new(&env, &contract_id);

    let user = Address::generate(&env);
    client.initialize(&token_a, &token_b);
    client.add_liquidity(&user, &0, &1_000);
}

#[test]
#[should_panic(expected = "insufficient lp shares")]
fn test_remove_too_many_shares() {
    let env = Env::default();
    env.mock_all_auths();
    let token_a = env.register(MockToken, ());
    let token_b = env.register(MockToken, ());
    let contract_id = env.register(SwapPool, ());
    let client = SwapPoolClient::new(&env, &contract_id);

    let user = Address::generate(&env);
    MockTokenClient::new(&env, &token_a).mint(&user, &10_000);
    MockTokenClient::new(&env, &token_b).mint(&user, &10_000);

    client.initialize(&token_a, &token_b);
    client.add_liquidity(&user, &1_000, &1_000);
    client.remove_liquidity(&user, &2_000); // user only has 1000 shares
}

#[test]
fn test_second_liquidity_provider() {
    let env = Env::default();
    env.mock_all_auths();
    let token_a = env.register(MockToken, ());
    let token_b = env.register(MockToken, ());
    let contract_id = env.register(SwapPool, ());
    let client = SwapPoolClient::new(&env, &contract_id);

    let user1 = Address::generate(&env);
    let user2 = Address::generate(&env);
    MockTokenClient::new(&env, &token_a).mint(&user1, &10_000);
    MockTokenClient::new(&env, &token_b).mint(&user1, &10_000);
    MockTokenClient::new(&env, &token_a).mint(&user2, &10_000);
    MockTokenClient::new(&env, &token_b).mint(&user2, &10_000);

    client.initialize(&token_a, &token_b);
    client.add_liquidity(&user1, &1_000, &1_000);

    // user2 adds 500/500
    // shares = min(500*1000/1000, 500*1000/1000) = 500
    let shares = client.add_liquidity(&user2, &500, &500);
    assert_eq!(shares, 500);

    assert_eq!(client.get_lp_balance(&user1), 1_000);
    assert_eq!(client.get_lp_balance(&user2), 500);

    let (ra, rb) = client.get_reserves();
    assert_eq!(ra, 1_500);
    assert_eq!(rb, 1_500);
}
