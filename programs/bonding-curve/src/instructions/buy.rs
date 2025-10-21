use anchor_lang::prelude::*;
use anchor_spl::token::{Token, TokenAccount};
use crate::state::{LiquidityPool, LiquidityPoolAccount};
use crate::utils::calculate_tokens_out;
use crate::utils::calculate_fee;
use crate::errors::CustomError;

#[derive(Accounts)]
pub struct Buy<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(mut, has_one = token)]
    pub liquidity_pool: Account<'info, LiquidityPool>,
    #[account(mut)]
    pub user_token: Account<'info, TokenAccount>, // User's ATA
    #[account(mut)]
    pub token_vault: Account<'info, TokenAccount>, // Escrow token vault
    #[account(mut)]
    pub sol_vault: AccountInfo<'info>, // Escrow SOL vault (system account)
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<Buy>, amount: u64) -> Result<()> {
    ctx.accounts.liquidity_pool.buy(
        &mut ctx.accounts.user_token,
        &mut ctx.accounts.token_vault,
        &mut ctx.accounts.sol_vault,
        &ctx.accounts.user,
        amount,
        &ctx.accounts.token_program,
        &ctx.accounts.system_program,
    )
}