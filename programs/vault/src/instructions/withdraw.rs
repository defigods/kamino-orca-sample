use crate::{errors::ErrorCode, state::Vault, utils::calculate_token_amounts_from_shares};
use anchor_lang::{prelude::*, solana_program::program::invoke_signed};
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{self, Mint, Token, TokenAccount, Transfer},
};
use spl_token::instruction::burn_checked;
use whirlpool_cpi::state::*;

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        mut,
        seeds = [b"vault".as_ref(), whirlpool.key().as_ref()],
        bump,
    )]
    pub vault: Box<Account<'info, Vault>>,

    #[account(mut, address = vault.whirlpool)]
    pub whirlpool: Box<Account<'info, Whirlpool>>,

    #[account(address = vault.token_mint_a)]
    pub token_mint_a: Account<'info, Mint>,
    #[account(address = vault.token_mint_b)]
    pub token_mint_b: Account<'info, Mint>,

    #[account(mut, token::mint = token_mint_a, token::authority = payer)]
    pub token_owner_a: Account<'info, TokenAccount>,
    #[account(mut, token::mint = token_mint_b, token::authority = payer)]
    pub token_owner_b: Account<'info, TokenAccount>,

    #[account(mut, constraint = token_vault_a.key() == vault.token_vault_a)]
    pub token_vault_a: Account<'info, TokenAccount>,
    #[account(mut, constraint = token_vault_b.key() == vault.token_vault_b)]
    pub token_vault_b: Account<'info, TokenAccount>,

    #[account(mut, address = vault.share_mint)]
    pub share_mint: Account<'info, Mint>,

    #[account(
        mut,
        associated_token::mint = share_mint,
        associated_token::authority = payer
    )]
    pub token_owner_share: Account<'info, TokenAccount>,

    #[account(address = token::ID)]
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

pub fn handler(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let token_program = &ctx.accounts.token_program;
    let vault = &mut ctx.accounts.vault;
    let share_mint = &ctx.accounts.share_mint;

    require!(share_mint.supply > 0, ErrorCode::NoSharesAvailable);
    require!(amount > 0, ErrorCode::InvalidShareAmount);

    let (amount_a, amount_b, share_amount, withdraw_value) = calculate_token_amounts_from_shares(
        &ctx.accounts.whirlpool,
        vault.lower_tick,
        vault.upper_tick,
        &ctx.accounts.token_mint_a,
        &ctx.accounts.token_mint_b,
        &ctx.accounts.share_mint,
        ctx.accounts.token_vault_a.amount,
        ctx.accounts.token_vault_b.amount,
        amount,
        vault.price_a,
        vault.price_b,
    )
    .unwrap();
    vault.total_deposits -= withdraw_value;

    token::transfer(
        CpiContext::new_with_signer(
            token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.token_vault_a.to_account_info(),
                to: ctx.accounts.token_owner_a.to_account_info(),
                authority: vault.to_account_info(),
            },
            &[&vault.seeds()],
        ),
        amount_a,
    )?;

    token::transfer(
        CpiContext::new_with_signer(
            token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.token_vault_b.to_account_info(),
                to: ctx.accounts.token_owner_b.to_account_info(),
                authority: vault.to_account_info(),
            },
            &[&vault.seeds()],
        ),
        amount_b,
    )?;

    invoke_signed(
        &burn_checked(
            token_program.key,
            ctx.accounts.token_owner_share.to_account_info().key,
            ctx.accounts.share_mint.to_account_info().key,
            ctx.accounts.payer.to_account_info().key,
            &[],
            share_amount,
            ctx.accounts.share_mint.decimals,
        )?,
        &[
            token_program.to_account_info(),
            ctx.accounts.token_owner_share.to_account_info(),
            ctx.accounts.share_mint.to_account_info(),
            ctx.accounts.payer.to_account_info(),
        ],
        &[],
    )?;

    Ok(())
}
