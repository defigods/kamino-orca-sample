use anchor_lang::prelude::*;
use anchor_spl::token::Mint;
use orca_whirlpools_core::{try_get_amount_delta_a, try_get_amount_delta_b};
use whirlpool_cpi::state::Whirlpool;

pub fn calculate_shares_from_token_amounts(
    token_mint_a: &Mint,
    token_mint_b: &Mint,
    share_mint: &Mint,
    total_deposits: u128,
    amount_a: u64,
    amount_b: u64,
    price_a: u128,
    price_b: u128,
) -> Result<(u64, u128)> {
    let decimals_a = token_mint_a.decimals as u32;
    let decimals_b = token_mint_b.decimals as u32;
    let share_decimals = share_mint.decimals as u32;

    let scaling_factor_a = 10u128.pow(decimals_a);
    let scaling_factor_b = 10u128.pow(decimals_b);
    let share_scaling_factor = 10u128.pow(share_decimals);

    let value_a = (amount_a as u128)
        .checked_mul(price_a)
        .unwrap()
        .checked_mul(scaling_factor_b)
        .unwrap()
        .checked_div(scaling_factor_a)
        .unwrap();
    let value_b = (amount_b as u128)
        .checked_mul(price_b)
        .unwrap()
        .checked_mul(scaling_factor_a)
        .unwrap()
        .checked_div(scaling_factor_b)
        .unwrap();
    let deposit_value = value_a + value_b;
    let share_amount = if share_mint.supply == 0 {
        deposit_value as u64
    } else {
        (deposit_value)
            .checked_mul(share_mint.supply as u128)
            .unwrap()
            .checked_div(total_deposits)
            .unwrap() as u64
    };
    let share_amount = share_amount
        .checked_div(share_scaling_factor as u64)
        .unwrap() as u64;

    Ok((share_amount, deposit_value))
}

pub fn calculate_token_amounts_from_shares(
    whirlpool: &Whirlpool,
    lower_tick: i32,
    upper_tick: i32,
    token_mint_a: &Mint,
    token_mint_b: &Mint,
    share_mint: &Mint,
    vault_amount_a: u64,
    vault_amount_b: u64,
    share_amount: u64,
    price_a: u128,
    price_b: u128,
) -> Result<(u64, u64, u64, u128)> {
    let mut delta_a: u64 = 0;
    let mut delta_b: u64 = 0;

    let liquidity: u128 = whirlpool.liquidity;

    let current_tick = whirlpool.tick_current_index;
    let sqrt_price = whirlpool.sqrt_price;

    if current_tick < lower_tick {
        delta_a = try_get_amount_delta_a(price_a, price_b, liquidity, false).unwrap();
    } else if current_tick < upper_tick {
        delta_a = try_get_amount_delta_a(sqrt_price, price_b, liquidity, false).unwrap();
        delta_b = try_get_amount_delta_b(price_a, sqrt_price, liquidity, false).unwrap();
    } else {
        delta_b = try_get_amount_delta_b(price_a, price_b, liquidity, false).unwrap();
    }

    let total_value_a = vault_amount_a + delta_a;
    let total_value_b = vault_amount_b + delta_b;

    let portion_a = total_value_a
        .checked_mul(share_amount)
        .unwrap()
        .checked_div(share_mint.supply)
        .unwrap();
    let portion_b = total_value_b
        .checked_mul(share_amount)
        .unwrap()
        .checked_div(share_mint.supply)
        .unwrap();

    let mut amount = share_amount;
    let amount_a = if portion_a > vault_amount_a {
        amount = share_amount
            .checked_mul(vault_amount_a)
            .unwrap()
            .checked_div(portion_a)
            .unwrap();
        vault_amount_a
    } else {
        portion_a
    };

    let amount_b = if portion_b > vault_amount_b {
        amount = amount
            .checked_mul(vault_amount_b)
            .unwrap()
            .checked_div(portion_b)
            .unwrap();
        vault_amount_b
    } else {
        portion_b
    };

    let decimals_a = token_mint_a.decimals as u32;
    let decimals_b = token_mint_b.decimals as u32;
    let scaling_factor_a = 10u128.pow(decimals_a);
    let scaling_factor_b = 10u128.pow(decimals_b);
    let value_a = (amount_a as u128)
        .checked_mul(price_a)
        .unwrap()
        .checked_mul(scaling_factor_b)
        .unwrap()
        .checked_div(scaling_factor_a)
        .unwrap();
    let value_b = (amount_b as u128)
        .checked_mul(price_b)
        .unwrap()
        .checked_mul(scaling_factor_a)
        .unwrap()
        .checked_div(scaling_factor_b)
        .unwrap();

    Ok((amount_a, amount_b, amount, value_a + value_b))
}
