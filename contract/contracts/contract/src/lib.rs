#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env};

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    TokenA,
    TokenB,
    ReserveA,
    ReserveB,
    TotalShares,
    UserShares(Address),
}

#[contract]
pub struct SwapPool;

#[contractimpl]
impl SwapPool {
    pub fn initialize(env: Env, token_a: Address, token_b: Address) {
        assert!(!env.storage().instance().has(&DataKey::TokenA), "already initialized");
        env.storage().instance().set(&DataKey::TokenA, &token_a);
        env.storage().instance().set(&DataKey::TokenB, &token_b);
        env.storage().instance().set(&DataKey::ReserveA, &0i128);
        env.storage().instance().set(&DataKey::ReserveB, &0i128);
        env.storage().instance().set(&DataKey::TotalShares, &0i128);
    }

    pub fn add_liquidity(env: Env, user: Address, amount_a: i128, amount_b: i128) -> i128 {
        user.require_auth();
        assert!(amount_a > 0 && amount_b > 0, "amounts must be positive");
        let token_a: Address = env.storage().instance().get(&DataKey::TokenA).unwrap();
        let token_b: Address = env.storage().instance().get(&DataKey::TokenB).unwrap();
        let reserve_a: i128 = env.storage().instance().get(&DataKey::ReserveA).unwrap();
        let reserve_b: i128 = env.storage().instance().get(&DataKey::ReserveB).unwrap();
        let total_shares: i128 = env.storage().instance().get(&DataKey::TotalShares).unwrap();

        let shares = if total_shares == 0 {
            core::cmp::min(amount_a, amount_b)
        } else {
            let shares_a = amount_a * total_shares / reserve_a;
            let shares_b = amount_b * total_shares / reserve_b;
            core::cmp::min(shares_a, shares_b)
        };
        assert!(shares > 0, "zero shares minted");

        token::Client::new(&env, &token_a).transfer(&user, &env.current_contract_address(), &amount_a);
        token::Client::new(&env, &token_b).transfer(&user, &env.current_contract_address(), &amount_b);

        env.storage().instance().set(&DataKey::ReserveA, &(reserve_a + amount_a));
        env.storage().instance().set(&DataKey::ReserveB, &(reserve_b + amount_b));
        let new_total = total_shares + shares;
        env.storage().instance().set(&DataKey::TotalShares, &new_total);
        let user_shares: i128 = env.storage().persistent().get(&DataKey::UserShares(user.clone())).unwrap_or(0);
        env.storage().persistent().set(&DataKey::UserShares(user), &(user_shares + shares));
        shares
    }

    pub fn remove_liquidity(env: Env, user: Address, shares: i128) -> (i128, i128) {
        user.require_auth();
        assert!(shares > 0, "shares must be positive");
        let total_shares: i128 = env.storage().instance().get(&DataKey::TotalShares).unwrap();
        let user_shares: i128 = env.storage().persistent().get(&DataKey::UserShares(user.clone())).unwrap_or(0);
        assert!(user_shares >= shares, "insufficient lp shares");

        let reserve_a: i128 = env.storage().instance().get(&DataKey::ReserveA).unwrap();
        let reserve_b: i128 = env.storage().instance().get(&DataKey::ReserveB).unwrap();
        let out_a = reserve_a * shares / total_shares;
        let out_b = reserve_b * shares / total_shares;

        let token_a: Address = env.storage().instance().get(&DataKey::TokenA).unwrap();
        let token_b: Address = env.storage().instance().get(&DataKey::TokenB).unwrap();
        token::Client::new(&env, &token_a).transfer(&env.current_contract_address(), &user, &out_a);
        token::Client::new(&env, &token_b).transfer(&env.current_contract_address(), &user, &out_b);

        env.storage().instance().set(&DataKey::ReserveA, &(reserve_a - out_a));
        env.storage().instance().set(&DataKey::ReserveB, &(reserve_b - out_b));
        env.storage().instance().set(&DataKey::TotalShares, &(total_shares - shares));
        env.storage().persistent().set(&DataKey::UserShares(user), &(user_shares - shares));
        (out_a, out_b)
    }

    pub fn swap(env: Env, user: Address, token_in: Address, amount_in: i128) -> i128 {
        user.require_auth();
        assert!(amount_in > 0, "amount must be positive");
        let token_a: Address = env.storage().instance().get(&DataKey::TokenA).unwrap();
        let token_b: Address = env.storage().instance().get(&DataKey::TokenB).unwrap();
        let reserve_a: i128 = env.storage().instance().get(&DataKey::ReserveA).unwrap();
        let reserve_b: i128 = env.storage().instance().get(&DataKey::ReserveB).unwrap();

        let (reserve_in, reserve_out, token_out, is_a_in) = if token_in == token_a {
            (reserve_a, reserve_b, token_b, true)
        } else if token_in == token_b {
            (reserve_b, reserve_a, token_a, false)
        } else {
            panic!("invalid token")
        };
        assert!(reserve_in > 0 && reserve_out > 0, "no liquidity");

        // Constant product: amount_out = (amount_in * 997 * reserve_out) / (reserve_in * 1000 + amount_in * 997)
        let fee_adj = amount_in * 997;
        let amount_out = (fee_adj * reserve_out) / (reserve_in * 1000 + fee_adj);
        assert!(amount_out > 0, "output too small");
        assert!(amount_out < reserve_out, "insufficient reserve");

        token::Client::new(&env, &token_in).transfer(&user, &env.current_contract_address(), &amount_in);
        token::Client::new(&env, &token_out).transfer(&env.current_contract_address(), &user, &amount_out);

        if is_a_in {
            env.storage().instance().set(&DataKey::ReserveA, &(reserve_a + amount_in));
            env.storage().instance().set(&DataKey::ReserveB, &(reserve_b - amount_out));
        } else {
            env.storage().instance().set(&DataKey::ReserveA, &(reserve_a - amount_out));
            env.storage().instance().set(&DataKey::ReserveB, &(reserve_b + amount_in));
        }
        amount_out
    }

    pub fn get_reserves(env: Env) -> (i128, i128) {
        let ra: i128 = env.storage().instance().get(&DataKey::ReserveA).unwrap_or(0);
        let rb: i128 = env.storage().instance().get(&DataKey::ReserveB).unwrap_or(0);
        (ra, rb)
    }

    pub fn get_price(env: Env, token_in: Address) -> i128 {
        let token_a: Address = env.storage().instance().get(&DataKey::TokenA).unwrap();
        let reserve_a: i128 = env.storage().instance().get(&DataKey::ReserveA).unwrap();
        let reserve_b: i128 = env.storage().instance().get(&DataKey::ReserveB).unwrap();
        if token_in == token_a {
            reserve_b * 1_000_000_000 / reserve_a
        } else {
            reserve_a * 1_000_000_000 / reserve_b
        }
    }

    pub fn get_lp_balance(env: Env, user: Address) -> i128 {
        env.storage().persistent().get(&DataKey::UserShares(user)).unwrap_or(0)
    }
}

mod test;
