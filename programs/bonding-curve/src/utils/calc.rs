use anchor_lang::prelude::*;

pub const LAMPORTS_PER_SOL: u64 = 1_000_000_000;

pub fn calculate_tokens_out(sol_in: u64, sol_reserves: u64, token_reserves: u64) -> u64 {
    if sol_reserves == 0 { return sol_in; } // Initial approx
    let num: u128 = (sol_in as u128).saturating_mul(token_reserves as u128);
    let den: u128 = (sol_reserves as u128).saturating_add(sol_in as u128);
    (num / den) as u64
}

pub fn calculate_sol_out(token_in: u64, sol_reserves: u64, token_reserves: u64) -> u64 {
    if token_reserves == 0 { return 0; }
    let num: u128 = (token_in as u128).saturating_mul(sol_reserves as u128);
    let den: u128 = (token_reserves as u128).saturating_add(token_in as u128);
    (num / den) as u64
}

pub fn calculate_fee(amount: u64, basis_points: u16) -> u64 {
    let fee: u128 = (amount as u128).saturating_mul(basis_points as u128) / 10_000u128;
    fee as u64
}