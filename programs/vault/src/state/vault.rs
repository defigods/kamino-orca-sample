use crate::errors::ErrorCode;
use anchor_lang::prelude::*;

#[account]
#[derive(Default)]
pub struct Vault {
    pub vault_bump: [u8; 1],
    pub whirlpool: Pubkey,
    pub position: Pubkey,
    pub lower_tick: i32,
    pub upper_tick: i32,

    pub token_mint_a: Pubkey,
    pub token_mint_b: Pubkey,

    pub token_vault_a: Pubkey,
    pub token_vault_b: Pubkey,

    pub share_mint: Pubkey,
    pub total_deposits: u128,

    pub price_a: u128,
    pub price_b: u128,
}

impl Vault {
    pub const LEN: usize = 8 + 8 + 32 + 32 + 4 + 4 + 32 + 32 + 32 + 32 + 32 + 16 + 16 + 16;

    pub fn seeds(&self) -> [&[u8]; 3] {
        [
            &b"vault"[..],
            self.whirlpool.as_ref(),
            self.vault_bump.as_ref(),
        ]
    }

    #[allow(clippy::too_many_arguments)]
    pub fn initialize(
        &mut self,
        bump: u8,
        whirlpool: Pubkey,
        token_mint_a: Pubkey,
        token_mint_b: Pubkey,
        token_vault_a: Pubkey,
        token_vault_b: Pubkey,
        share_mint: Pubkey,
        lower_tick: i32,
        upper_tick: i32,
        price_a: u128,
        price_b: u128,
    ) -> Result<()> {
        if token_mint_a.ge(&token_mint_b) {
            return Err(ErrorCode::InvalidTokenMintOrder.into());
        }

        self.vault_bump = [bump];
        self.whirlpool = whirlpool;

        self.token_mint_a = token_mint_a;
        self.token_mint_b = token_mint_b;

        self.token_vault_a = token_vault_a;
        self.token_vault_b = token_vault_b;

        self.share_mint = share_mint;

        self.update_ticks(lower_tick, upper_tick);
        self.update_prices(price_a, price_b);

        Ok(())
    }

    pub fn update_ticks(&mut self, lower_tick: i32, upper_tick: i32) {
        self.lower_tick = lower_tick;
        self.upper_tick = upper_tick;
    }

    pub fn update_prices(&mut self, price_a: u128, price_b: u128) {
        self.price_a = price_a;
        self.price_b = price_b;
    }
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Default, Copy)]
pub struct VaultBumps {
    pub vault_bump: u8,
}
