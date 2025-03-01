use crate::state::Vault;
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{self, Mint, Token, TokenAccount},
};
use whirlpool_cpi::{program::Whirlpool as WhirlpoolProgram, state::*};

#[derive(Accounts)]
pub struct OpenPosition<'info> {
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
    #[account(mut)]
    pub position_mint: Account<'info, Mint>,
    #[account(mut)]
    pub position_token_account: Account<'info, TokenAccount>,

    #[account(address = token::ID)]
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

pub fn handler(ctx: Context<OpenPosition>, lower_tick: i32, upper_tick: i32) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    vault.update_ticks(lower_tick, upper_tick);

    let cpi_program = ctx.accounts.whirlpool_program.to_account_info();
    let cpi_accounts = whirlpool_cpi::cpi::accounts::OpenPosition {
        funder: ctx.accounts.payer.to_account_info(),
        owner: ctx.accounts.payer.to_account_info(),
        position: ctx.accounts.position.to_account_info(),
        position_mint: ctx.accounts.position_mint.to_account_info(),
        position_token_account: ctx.accounts.position_token_account.to_account_info(),
        whirlpool: ctx.accounts.whirlpool.to_account_info(),
        token_program: ctx.accounts.token_program.to_account_info(),
        system_program: ctx.accounts.system_program.to_account_info(),
        rent: ctx.accounts.rent.to_account_info(),
        associated_token_program: ctx.accounts.associated_token_program.to_account_info(),
    };
    let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
    whirlpool_cpi::cpi::open_position(
        cpi_ctx,
        whirlpool_cpi::state::OpenPositionBumps { position_bump: 0 },
        lower_tick,
        upper_tick,
    )?;

    vault.position = ctx.accounts.position.key();

    Ok(())
}
