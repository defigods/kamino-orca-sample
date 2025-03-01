use crate::{state::Vault, utils::calculate_shares_from_token_amounts};
use anchor_lang::{prelude::*, solana_program::program::invoke_signed};
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{self, Mint, Token, TokenAccount, Transfer},
};
use spl_token::instruction::mint_to;
use whirlpool_cpi::state::Whirlpool;

#[derive(Accounts)]
pub struct Deposit<'info> {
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

    #[account(mut, address = vault.token_vault_a)]
    pub token_vault_a: Account<'info, TokenAccount>,
    #[account(mut, address = vault.token_vault_b)]
    pub token_vault_b: Account<'info, TokenAccount>,

    #[account(mut, address = vault.share_mint)]
    pub share_mint: Account<'info, Mint>,

    #[account(
        init,
        payer = payer,
        associated_token::mint = share_mint,
        associated_token::authority = payer
    )]
    pub token_owner_share: Account<'info, TokenAccount>,

    #[account(address = token::ID)]
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

pub fn handler(ctx: Context<Deposit>, amount_a: u64, amount_b: u64) -> Result<()> {
    let token_program = &ctx.accounts.token_program;
    let vault = &mut ctx.accounts.vault;
    let share_mint = &ctx.accounts.share_mint;

    let (share_amount, deposit_value) = calculate_shares_from_token_amounts(
        &ctx.accounts.token_mint_a,
        &ctx.accounts.token_mint_b,
        &share_mint,
        vault.total_deposits,
        amount_a,
        amount_b,
        vault.price_a,
        vault.price_b,
    )
    .unwrap();
    vault.total_deposits += deposit_value;

    token::transfer(
        CpiContext::new(
            token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.token_owner_a.to_account_info(),
                to: ctx.accounts.token_vault_a.to_account_info(),
                authority: ctx.accounts.payer.to_account_info(),
            },
        ),
        amount_a as u64,
    )?;

    token::transfer(
        CpiContext::new(
            token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.token_owner_b.to_account_info(),
                to: ctx.accounts.token_vault_b.to_account_info(),
                authority: ctx.accounts.payer.to_account_info(),
            },
        ),
        amount_b as u64,
    )?;

    invoke_signed(
        &mint_to(
            token_program.key,
            ctx.accounts.share_mint.to_account_info().key,
            ctx.accounts.token_owner_share.to_account_info().key,
            vault.to_account_info().key,
            &[vault.to_account_info().key],
            share_amount as u64,
        )?,
        &[
            ctx.accounts.share_mint.to_account_info(),
            ctx.accounts.token_owner_share.to_account_info(),
            vault.to_account_info(),
            token_program.to_account_info(),
        ],
        &[&vault.seeds()],
    )?;

    Ok(())
}
