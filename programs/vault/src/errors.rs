use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Token Mint in wrong order")]
    InvalidTokenMintOrder, // 0x1770 (6000)
    #[msg("No shares available to withdraw.")]
    NoSharesAvailable, // 0x1771 (6001)
    #[msg("Invalid share amount.")]
    InvalidShareAmount, // 0x1772 (6002)
}
