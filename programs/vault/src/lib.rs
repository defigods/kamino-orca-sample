use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;
pub mod utils;

use crate::state::VaultBumps;
use instructions::*;

declare_id!("n6KbozYYRo3swwpaXyxDNTCW71EiaBfDkWjA8RiNiJB");

#[program]
pub mod vault {
    use super::*;

    pub fn create_vault(
        ctx: Context<CreateVault>,
        bumps: VaultBumps,
        lower_tick: i32,
        upper_tick: i32,
        price_a: u128,
        price_b: u128,
    ) -> Result<()> {
        instructions::create_vault::handler(ctx, bumps, lower_tick, upper_tick, price_a, price_b)
    }

    pub fn add_liquidity(
        ctx: Context<AddLiquidity>,
        liquidity: u128,
        max_amount_a: u64,
        max_amount_b: u64,
    ) -> Result<()> {
        instructions::add_liquidity::handler(ctx, liquidity, max_amount_a, max_amount_b)
    }

    pub fn open_position(
        ctx: Context<OpenPosition>,
        lower_tick: i32,
        upper_tick: i32,
    ) -> Result<()> {
        instructions::open_position::handler(ctx, lower_tick, upper_tick)
    }

    pub fn close_position(ctx: Context<ClosePosition>) -> Result<()> {
        instructions::close_position::handler(ctx)
    }

    pub fn deposit(ctx: Context<Deposit>, amount_a: u64, amount_b: u64) -> Result<()> {
        instructions::deposit::handler(ctx, amount_a, amount_b)
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        instructions::withdraw::handler(ctx, amount)
    }
}
