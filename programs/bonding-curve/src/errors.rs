use anchor_lang::prelude::*;

#[error_code]
pub enum CustomError {
    #[msg("Invalid amount")]
    InvalidAmount,
    #[msg("Not enough tokens in vault")]
    NotEnoughTokenInVault,
    #[msg("Not enough SOL in vault")]
    NotEnoughSolInVault,
    #[msg("Token amount to sell too big")]
    TokenAmountToSellTooBig,
    #[msg("Already graduated to DEX")]
    AlreadyGraduated,
    // Add more
}