use anchor_lang::prelude::*;

pub mod instructions;
pub mod utils;
pub mod consts;
pub mod errors;
pub mod state;

use crate::instructions::*;
use crate::state::LiquidityPool; // For contexts

declare_id!("2RvPPes11jGU8CDZDPLZdKRGZEtWye5ZTJ4PZCKJuUoZ"); // Your ID here

#[program]
pub mod bonding_curve {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, total_supply: u64, decimals: u8, migration_target_sol: u64, fee_basis_points: u16) -> Result<()> {
        instructions::initialize::handler(ctx, total_supply, decimals, migration_target_sol, fee_basis_points)
    }

    pub fn create_pool(ctx: Context<CreatePool>) -> Result<()> {
        instructions::create_pool::handler(ctx)
    }

    pub fn add_liquidity(ctx: Context<AddLiquidity>) -> Result<()> {
        instructions::add_liquidity::handler(ctx)
    }

    pub fn remove_liquidity(ctx: Context<RemoveLiquidity>, bump: u8) -> Result<()> {
        instructions::remove_liquidity::handler(ctx, bump)
    }

    pub fn buy(ctx: Context<Buy>, amount: u64) -> Result<()> {
        instructions::buy::handler(ctx, amount)
    }

    pub fn sell(ctx: Context<Sell>, amount: u64, bump: u8) -> Result<()> {
        instructions::sell::handler(ctx, amount, bump)
    }
}