use crate::state::{Vault, VaultBumps};
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount};
use whirlpool_cpi::state::Whirlpool;

#[derive(Accounts)]
pub struct CreateVault<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(init,
        seeds = [b"vault".as_ref(), whirlpool.key().as_ref()],
        bump,
        payer = payer,
        space = Vault::LEN,
    )]
    pub vault: Box<Account<'info, Vault>>,

    pub whirlpool: Box<Account<'info, Whirlpool>>,
    pub token_mint_a: Account<'info, Mint>,
    pub token_mint_b: Account<'info, Mint>,

    #[account(init,
        payer = payer,
        token::mint = token_mint_a,
        token::authority = vault)]
    pub token_vault_a: Account<'info, TokenAccount>,

    #[account(init,
        payer = payer,
        token::mint = token_mint_b,
        token::authority = vault)]
    pub token_vault_b: Account<'info, TokenAccount>,

    #[account(init,
        payer = payer,
        mint::authority = vault,
        mint::decimals = 6,
        seeds = [b"share_mint".as_ref(), token_mint_a.key().as_ref(), token_mint_b.key().as_ref()],
        bump,
    )]
    pub share_mint: Account<'info, Mint>,

    #[account(address = token::ID)]
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn handler(
    ctx: Context<CreateVault>,
    _bumps: VaultBumps,
    lower_tick: i32,
    upper_tick: i32,
    price_a: u128,
    price_b: u128,
) -> Result<()> {
    let vault = &mut ctx.accounts.vault;

    vault.initialize(
        ctx.bumps.vault,
        ctx.accounts.whirlpool.key(),
        ctx.accounts.token_mint_a.key(),
        ctx.accounts.token_mint_b.key(),
        ctx.accounts.token_vault_a.key(),
        ctx.accounts.token_vault_b.key(),
        ctx.accounts.share_mint.key(),
        lower_tick,
        upper_tick,
        price_a,
        price_b,
    )?;

    Ok(())
}
