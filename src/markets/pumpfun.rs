use solana_instruction::AccountMeta;
use solana_pubkey::Pubkey;

use crate::constants::{SPL_ATA_PROGRAM, SYSTEM_PROGRAM};

use super::{push_ro, push_w};

pub(crate) const PUMPFUN_AMM: Pubkey = Pubkey::from_str_const("pAMMBay6oceH9fJKBRHGP5D4bD4sWpmSwMn52FMfXEA");
pub(crate) const PUMPFUN_GLOBAL_CONFIG: Pubkey =
    Pubkey::from_str_const("ADyA8hdefvWN2dbGGWFotbzWxrAvLW83WG6QCVXvJKqw");
pub(crate) const PUMPFUN_EVENT_AUTHORITY: Pubkey =
    Pubkey::from_str_const("GS4CU59F31iL7aR2Q8zVS8DRrcRnXX1yjQ66TqNVQnaR");
pub(crate) const PUMPFUN_GLOBAL_ACCUMULATOR: Pubkey =
    Pubkey::from_str_const("C2aFPdENg4A2HQsmrd5rTw5TaYBX5Ku887cWjbFKtZpw");
pub(crate) const PUMPFUN_FEE_CONFIG: Pubkey = Pubkey::from_str_const("5PHirr8joyTMp9JMm6nW7hNDVyEYdkzDqazxPD7RaTjx");
pub(crate) const PUMPFUN_FEE_PROGRAM: Pubkey = Pubkey::from_str_const("pfeeUxB6jkeY1Hxd7CsFCAjcbHA9rWtchMGdZ6VojVZ");

/// Pump's bonding curve program (market 42).
pub const PUMPFUN_CURVE: Pubkey = Pubkey::from_str_const("6EF8rrecthR5Dkzon8Nwu78hRvfCKubJ14M5uBEwF6P");
pub(crate) const PUMPFUN_CURVE_GLOBAL: Pubkey = Pubkey::from_str_const("4wTV1YmiEkRvAtNtsSGPtUrqRYQMe5SKy2uB4Jjaxnjf");
pub(crate) const PUMPFUN_CURVE_FEE_CONFIG: Pubkey =
    Pubkey::from_str_const("8Wf5TiAheLUqBrKXeYg2JtAFFMWtKdG2BSFgqUcPVwTt");
pub(crate) const PUMPFUN_CURVE_EVENT_AUTHORITY: Pubkey =
    Pubkey::from_str_const("Ce6TQqeHC9p8KetsN6JsjHK7UTZk7nasjjnr7XxXp9F1");

/// The curve of a coin: PDA `["bonding-curve", mint]`.
pub fn curve_address(base_mint: Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[b"bonding-curve", base_mint.as_ref()], &PUMPFUN_CURVE).0
}

/// A trader's volume account on the curve program: PDA `["user_volume_accumulator", user]`. It is
/// not PumpSwap's.
pub fn curve_user_volume_accumulator(user: Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[b"user_volume_accumulator", user.as_ref()], &PUMPFUN_CURVE).0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PumpfunAmmAccounts {
    pub pool: Pubkey,
    pub base_mint: Pubkey,
    pub quote_mint: Pubkey,
    pub pool_base_vault: Pubkey,
    pub pool_quote_vault: Pubkey,
    pub fee_recipient: Pubkey,
    pub fee_recipient_ata: Pubkey,
    pub base_token_program: Pubkey,
    pub quote_token_program: Pubkey,
    pub creator_vault_ata: Pubkey,
    pub creator_vault_authority: Pubkey,
    pub user_volume_accumulator: Pubkey,
    /// Slot 20. Required for cashback pools. When `None`, the SDK emits the
    /// documented read-only no-cashback placeholder, the Pumpfun AMM program id.
    pub user_volume_accumulator_wsol_ata: Option<Pubkey>,
    /// Slot 21. Required for creator-feature pools. When `None`, the SDK emits
    /// the documented pre-creator-feature placeholder, the Pumpfun AMM program id.
    pub pool_v2: Option<Pubkey>,
    pub swap_fee_recipient: Pubkey,
    pub swap_fee_ata: Pubkey,
}

/// PumpSwap v2's fixed 17-account trade layout (market ID 30).
///
/// `user` must equal `FindArbParams.signer`. User token accounts must match
/// the corresponding mint records in `FindArbParams.base` or `route_mints`,
/// in pool base/quote order for either swap direction.
/// Cashback pools must use [`PumpfunAmmAccounts`] (market ID 7), because
/// PumpSwap v2 does not support cashback pools.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PumpfunAmmV2Accounts {
    pub pool: Pubkey,
    pub user: Pubkey,
    pub base_mint: Pubkey,
    pub quote_mint: Pubkey,
    pub user_base_token_account: Pubkey,
    pub user_quote_token_account: Pubkey,
    pub pool_base_vault: Pubkey,
    pub pool_quote_vault: Pubkey,
    pub base_token_program: Pubkey,
    pub quote_token_program: Pubkey,
    pub user_volume_accumulator: Pubkey,
    /// The buyback recipient's quote-token ATA, not the recipient wallet.
    pub buyback_fee_recipient: Pubkey,
}

/// Pump's bonding curve, V3 trade layout (market ID 42, 17 accounts), for a coin that has not
/// moved to PumpSwap yet. Fixed-amount routes only (`FindArbParams.fixed_amount`).
///
/// `user` must equal `FindArbParams.signer`. The user token accounts must match the mint records
/// in `FindArbParams.base` or `route_mints`, in base/quote order for either swap direction. On a
/// curve quoted in SOL the quote mint is WSOL's and the quote account the signer's WSOL account:
/// Prism unwraps and wraps around the swap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PumpfunCurveAccounts {
    /// `curve_address(base_mint)`.
    pub bonding_curve: Pubkey,
    pub user: Pubkey,
    pub base_mint: Pubkey,
    /// WSOL's mint when the curve's quote mint (data offset 83) is all zeros.
    pub quote_mint: Pubkey,
    pub user_base_token_account: Pubkey,
    pub user_quote_token_account: Pubkey,
    /// The curve's ATA of the coin.
    pub curve_base_vault: Pubkey,
    /// The curve's ATA of the quote mint. The program checks the address on a SOL curve too,
    /// where the account need not exist.
    pub curve_quote_vault: Pubkey,
    pub base_token_program: Pubkey,
    pub quote_token_program: Pubkey,
    /// `curve_user_volume_accumulator(user)`.
    pub user_volume_accumulator: Pubkey,
    /// The buyback recipient's wallet on a SOL curve; on a token curve its ATA of the quote mint,
    /// which must exist.
    pub buyback_fee_recipient: Pubkey,
}

pub(super) fn append_amm(out: &mut Vec<AccountMeta>, accounts: PumpfunAmmAccounts) {
    let user_volume_wsol_ata = accounts.user_volume_accumulator_wsol_ata.unwrap_or(PUMPFUN_AMM);
    push_w(out, accounts.pool);
    push_ro(out, PUMPFUN_GLOBAL_CONFIG);
    push_ro(out, accounts.base_mint);
    push_ro(out, accounts.quote_mint);
    push_w(out, accounts.pool_base_vault);
    push_w(out, accounts.pool_quote_vault);
    push_ro(out, accounts.fee_recipient);
    push_w(out, accounts.fee_recipient_ata);
    push_ro(out, accounts.base_token_program);
    push_ro(out, accounts.quote_token_program);
    push_ro(out, SYSTEM_PROGRAM);
    push_ro(out, SPL_ATA_PROGRAM);
    push_ro(out, PUMPFUN_EVENT_AUTHORITY);
    push_ro(out, PUMPFUN_AMM);
    push_w(out, accounts.creator_vault_ata);
    push_ro(out, accounts.creator_vault_authority);
    push_ro(out, PUMPFUN_GLOBAL_ACCUMULATOR);
    push_w(out, accounts.user_volume_accumulator);
    push_ro(out, PUMPFUN_FEE_CONFIG);
    push_ro(out, PUMPFUN_FEE_PROGRAM);
    if user_volume_wsol_ata == PUMPFUN_AMM {
        push_ro(out, user_volume_wsol_ata);
    } else {
        push_w(out, user_volume_wsol_ata);
    }
    push_ro(out, accounts.pool_v2.unwrap_or(PUMPFUN_AMM));
    push_ro(out, accounts.swap_fee_recipient);
    push_w(out, accounts.swap_fee_ata);
}

pub(super) fn append_amm_v2(out: &mut Vec<AccountMeta>, accounts: PumpfunAmmV2Accounts) {
    push_w(out, accounts.pool);
    push_w(out, accounts.user);
    push_ro(out, PUMPFUN_GLOBAL_CONFIG);
    push_ro(out, accounts.base_mint);
    push_ro(out, accounts.quote_mint);
    push_w(out, accounts.user_base_token_account);
    push_w(out, accounts.user_quote_token_account);
    push_w(out, accounts.pool_base_vault);
    push_w(out, accounts.pool_quote_vault);
    push_ro(out, accounts.base_token_program);
    push_ro(out, accounts.quote_token_program);
    push_ro(out, SYSTEM_PROGRAM);
    push_w(out, accounts.user_volume_accumulator);
    push_ro(out, PUMPFUN_FEE_CONFIG);
    push_w(out, accounts.buyback_fee_recipient);
    push_ro(out, PUMPFUN_EVENT_AUTHORITY);
    push_ro(out, PUMPFUN_AMM);
}

pub(super) fn append_curve(out: &mut Vec<AccountMeta>, accounts: PumpfunCurveAccounts) {
    push_ro(out, PUMPFUN_CURVE_GLOBAL);
    push_ro(out, accounts.base_mint);
    push_ro(out, accounts.quote_mint);
    push_ro(out, accounts.base_token_program);
    push_ro(out, accounts.quote_token_program);
    push_w(out, accounts.bonding_curve);
    push_w(out, accounts.curve_base_vault);
    push_w(out, accounts.curve_quote_vault);
    push_w(out, accounts.user);
    push_w(out, accounts.user_base_token_account);
    push_w(out, accounts.user_quote_token_account);
    push_w(out, accounts.user_volume_accumulator);
    push_ro(out, PUMPFUN_CURVE_FEE_CONFIG);
    push_w(out, accounts.buyback_fee_recipient);
    push_ro(out, SYSTEM_PROGRAM);
    push_ro(out, PUMPFUN_CURVE_EVENT_AUTHORITY);
    push_ro(out, PUMPFUN_CURVE);
}
