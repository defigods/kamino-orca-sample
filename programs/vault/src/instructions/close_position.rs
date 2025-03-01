use crate::state::Vault;
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount};
use whirlpool_cpi::{program::Whirlpool as WhirlpoolProgram, state::*};

#[derive(Accounts)]
pub struct ClosePosition<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        seeds = [b"vault".as_ref(), whirlpool.key().as_ref()],
        bump,
    )]
    pub vault: Box<Account<'info, Vault>>,

    pub whirlpool_program: Program<'info, WhirlpoolProgram>,
    #[account(mut, address = vault.whirlpool)]
    pub whirlpool: Box<Account<'info, Whirlpool>>,

    #[account(mut)]
    pub position: Account<'info, Position>,

    #[account(mut, address = position.position_mint)]
    pub position_mint: Account<'info, Mint>,

    #[account(mut,
        constraint = position_token_account.amount == 1,
        constraint = position_token_account.mint == position.position_mint)]
    pub position_token_account: Box<Account<'info, TokenAccount>>,

    pub token_mint_a: Account<'info, Mint>,
    pub token_mint_b: Account<'info, Mint>,

    #[account(mut, constraint = token_whirlpool_vault_a.key() == whirlpool.token_vault_a)]
    pub token_whirlpool_vault_a: Box<Account<'info, TokenAccount>>,
    #[account(mut, constraint = token_whirlpool_vault_b.key() == whirlpool.token_vault_b)]
    pub token_whirlpool_vault_b: Box<Account<'info, TokenAccount>>,

    #[account(mut, constraint = token_vault_a.key() == whirlpool.token_vault_a)]
    pub token_vault_a: Box<Account<'info, TokenAccount>>,
    #[account(mut, constraint = token_vault_b.key() == whirlpool.token_vault_b)]
    pub token_vault_b: Box<Account<'info, TokenAccount>>,

    #[account(mut, has_one = whirlpool)]
    pub tick_array_lower: AccountLoader<'info, TickArray>,
    #[account(mut, has_one = whirlpool)]
    pub tick_array_upper: AccountLoader<'info, TickArray>,

    #[account(address = token::ID)]
    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<ClosePosition>) -> Result<()> {
    let collect_fee_cpi_accounts = whirlpool_cpi::cpi::accounts::CollectFees {
        whirlpool: ctx.accounts.whirlpool.to_account_info(),
        position_authority: ctx.accounts.payer.to_account_info(),
        position: ctx.accounts.position.to_account_info(),
        position_token_account: ctx.accounts.position_token_account.to_account_info(),
        token_owner_account_a: ctx.accounts.token_vault_a.to_account_info(),
        token_vault_a: ctx.accounts.token_whirlpool_vault_a.to_account_info(),
        token_owner_account_b: ctx.accounts.token_vault_b.to_account_info(),
        token_vault_b: ctx.accounts.token_whirlpool_vault_b.to_account_info(),
        token_program: ctx.accounts.token_program.to_account_info(),
    };
    let collect_fee_cpi_ctx = CpiContext::new(
        ctx.accounts.whirlpool_program.to_account_info(),
        collect_fee_cpi_accounts,
    );
    whirlpool_cpi::cpi::collect_fees(collect_fee_cpi_ctx)?;

    let decrease_liquidity_cpi_accounts = whirlpool_cpi::cpi::accounts::ModifyLiquidity {
        whirlpool: ctx.accounts.whirlpool.to_account_info(),
        token_program: ctx.accounts.token_program.to_account_info(),
        position_authority: ctx.accounts.payer.to_account_info(),
        position: ctx.accounts.position.to_account_info(),
        position_token_account: ctx.accounts.position_token_account.to_account_info(),
        token_owner_account_a: ctx.accounts.token_vault_a.to_account_info(),
        token_owner_account_b: ctx.accounts.token_vault_b.to_account_info(),
        token_vault_a: ctx.accounts.token_whirlpool_vault_a.to_account_info(),
        token_vault_b: ctx.accounts.token_whirlpool_vault_b.to_account_info(),
        tick_array_lower: ctx.accounts.tick_array_lower.to_account_info(),
        tick_array_upper: ctx.accounts.tick_array_upper.to_account_info(),
    };
    let decrease_liquidity_cpi_ctx = CpiContext::new(
        ctx.accounts.whirlpool_program.to_account_info(),
        decrease_liquidity_cpi_accounts,
    );
    whirlpool_cpi::cpi::decrease_liquidity(
        decrease_liquidity_cpi_ctx,
        ctx.accounts.position.liquidity,
        0,
        0,
    )?;

    let close_position_cpi_accounts = whirlpool_cpi::cpi::accounts::ClosePosition {
        position_authority: ctx.accounts.payer.to_account_info(),
        receiver: ctx.accounts.payer.to_account_info(),
        position: ctx.accounts.position.to_account_info(),
        position_mint: ctx.accounts.position_mint.to_account_info(),
        position_token_account: ctx.accounts.position_token_account.to_account_info(),
        token_program: ctx.accounts.token_program.to_account_info(),
    };
    let close_position_cpi_ctx = CpiContext::new(
        ctx.accounts.whirlpool_program.to_account_info(),
        close_position_cpi_accounts,
    );
    whirlpool_cpi::cpi::close_position(close_position_cpi_ctx)?;

    Ok(())
}
