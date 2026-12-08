//! Scorch, market ID 36.
//!
//! An exchange priced by one oracle account that its makers rewrite several
//! times a slot. Prism reaches it through the DFlow aggregator, as it does
//! BisonFi on market 34.
//!
//! Every account of a pair follows from its two mints, in the pair's order:
//! the pair config and both asset configs are PDAs of the pricing program
//! ([`pair_address`], [`asset_config_address`]), and each vault is the
//! associated token account of [`SCORCH_AUTHORITY`] ([`vault_address`]).
//! [`ScorchAccounts::from_mints`] builds the slice from the mints alone;
//! [`ScorchPair::decode`] reads the mints and vaults from a pair account the
//! caller fetched. The decoders perform no RPC call, and the caller checks
//! that each account is owned by [`SCORCH_PRICING`].
//!
//! Mint order: the seeds of a pair name mint A then mint B, and a pair exists
//! in one order only. On the 174 pairs live on 2026-12-08, side A is the
//! asset with the larger asset index ([`ScorchAssetConfig::asset_index`]);
//! the order is not a sort of the mint addresses.

use solana_instruction::AccountMeta;
use solana_pubkey::Pubkey;

use crate::{
    constants::{SPL_ATA_PROGRAM, SPL_TOKEN, SPL_TOKEN_2022, SYSTEM_PROGRAM, SYSVAR_INSTRUCTIONS},
    BuildError,
};

use super::{
    bisonfi::{DFLOW, DFLOW_EVENT_AUTHORITY},
    push_ro, push_w,
};

/// The Scorch program (market 36): the swap entry DFlow calls.
pub const SCORCH: Pubkey = Pubkey::from_str_const("SCoRcH8c2dpjvcJD6FiPbCSQyQgu3PcUAWj2Xxx3mqn");
/// Scorch's pricing program. It owns the oracle, the pair configs and the
/// asset configs, and their PDAs are its own.
pub const SCORCH_PRICING: Pubkey = Pubkey::from_str_const("ojh19ojaKduoJZuaJADhcVGp4xt1TcdAvZmpVsCorch");
/// Scorch's oracle account, the same for every pair.
pub const SCORCH_ORACLE: Pubkey = Pubkey::from_str_const("HLixVmXdBqzP1sXT9au4BHcvUjDgx5ev16cEJdd9tUSM");
/// Scorch's authority, the same for every pair. It owns every vault.
pub const SCORCH_AUTHORITY: Pubkey = Pubkey::from_str_const("EHcege7dok1iYs7SxL2XzDPvhg6XzMVcx2V5SkMUurJP");

/// The ten accounts of the slice that are the same for every pair, in slice
/// order: index 3, then 8 to 16. A lookup table holds these once, then each
/// pair's seven keys.
pub const SCORCH_SHARED_ACCOUNTS: [Pubkey; 10] = [
    SCORCH_ORACLE,
    SCORCH_AUTHORITY,
    SCORCH,
    SCORCH_PRICING,
    DFLOW,
    DFLOW_EVENT_AUTHORITY,
    SYSVAR_INSTRUCTIONS,
    SPL_ATA_PROGRAM,
    SPL_TOKEN_2022,
    SYSTEM_PROGRAM,
];

const MARKET: &str = "Scorch";

/// Pair config account size and tag (its first byte).
pub const PAIR_SIZE: usize = 658;
pub const PAIR_TAG: u8 = 2;
/// Asset config account size and tag (its first byte).
pub const ASSET_CONFIG_SIZE: usize = 624;
pub const ASSET_CONFIG_TAG: u8 = 1;
/// Oracle account size.
pub const ORACLE_SIZE: usize = 4_144;

const OFF_CONFIG_INDEX: usize = 14;
const OFF_CONFIG_MINT: usize = 16;
const OFF_PAIR_INDEX_A: usize = 14;
const OFF_PAIR_MINT_A: usize = 16;
const OFF_PAIR_VAULT_A: usize = 48;
const OFF_PAIR_INDEX_B: usize = 80;
const OFF_PAIR_MINT_B: usize = 82;
const OFF_PAIR_VAULT_B: usize = 114;

const VERSION_SEED: &[u8] = b"v0";

/// Accounts for Prism's Scorch market through DFlow (market 36).
///
/// The slice keeps side A then side B for either direction. Prism leaves out
/// a pair with a Token-2022 mint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScorchAccounts {
    /// The PDA `["pair_config", mint_a, mint_b, "v0"]` of [`SCORCH_PRICING`]
    /// ([`pair_address`]).
    pub pair: Pubkey,
    /// The PDA `["asset_config", mint_a, "v0"]` of [`SCORCH_PRICING`]
    /// ([`asset_config_address`]).
    pub asset_config_a: Pubkey,
    /// The same for mint B.
    pub asset_config_b: Pubkey,
    /// Pair data offset 48: the authority's associated token account of mint A.
    pub vault_a: Pubkey,
    /// Pair data offset 114.
    pub vault_b: Pubkey,
    /// Pair data offset 16.
    pub mint_a: Pubkey,
    /// Pair data offset 82.
    pub mint_b: Pubkey,
}

impl ScorchAccounts {
    /// The slice of the pair of two SPL Token mints, given in the pair's
    /// order (see the module note). Every address is derived here, with no
    /// account fetched: build the struct once per pair and keep it.
    ///
    /// The vaults are derived under SPL Token, the only mints Prism trades on
    /// Scorch. The other order of the same mints gives the address of a pair
    /// that does not exist.
    pub fn from_mints(mint_a: Pubkey, mint_b: Pubkey) -> Result<Self, BuildError> {
        Ok(Self {
            pair: pair_address(&mint_a, &mint_b).ok_or(NO_ADDRESS)?,
            asset_config_a: asset_config_address(&mint_a).ok_or(NO_ADDRESS)?,
            asset_config_b: asset_config_address(&mint_b).ok_or(NO_ADDRESS)?,
            vault_a: vault_address(&mint_a, &SPL_TOKEN).ok_or(NO_ADDRESS)?,
            vault_b: vault_address(&mint_b, &SPL_TOKEN).ok_or(NO_ADDRESS)?,
            mint_a,
            mint_b,
        })
    }
}

const NO_ADDRESS: BuildError = BuildError::AddressDerivationFailed { market: MARKET };

/// The assets, mints and vaults a pair config account names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScorchPair {
    /// Side A's asset index: its entry in the oracle.
    pub asset_index_a: u16,
    pub mint_a: Pubkey,
    pub vault_a: Pubkey,
    pub asset_index_b: u16,
    pub mint_b: Pubkey,
    pub vault_b: Pubkey,
}

impl ScorchPair {
    /// Reads a pair config account's data. Refuses another size or tag.
    pub fn decode(data: &[u8]) -> Result<Self, BuildError> {
        if data.len() != PAIR_SIZE || data.first() != Some(&PAIR_TAG) {
            return Err(BuildError::UnsupportedPoolState { market: MARKET, reason: "not a Scorch pair config account" });
        }
        Ok(Self {
            asset_index_a: read_u16(data, OFF_PAIR_INDEX_A)?,
            mint_a: read_key(data, OFF_PAIR_MINT_A)?,
            vault_a: read_key(data, OFF_PAIR_VAULT_A)?,
            asset_index_b: read_u16(data, OFF_PAIR_INDEX_B)?,
            mint_b: read_key(data, OFF_PAIR_MINT_B)?,
            vault_b: read_key(data, OFF_PAIR_VAULT_B)?,
        })
    }

    /// The pair's own address, derived from its mints.
    pub fn address(&self) -> Option<Pubkey> {
        pair_address(&self.mint_a, &self.mint_b)
    }

    /// The slice of the pair at `pair`, with both asset configs derived and
    /// the vaults the account names (right for a Token-2022 mint too, though
    /// Prism leaves such a pair out).
    pub fn accounts(&self, pair: Pubkey) -> Result<ScorchAccounts, BuildError> {
        Ok(ScorchAccounts {
            pair,
            asset_config_a: asset_config_address(&self.mint_a).ok_or(NO_ADDRESS)?,
            asset_config_b: asset_config_address(&self.mint_b).ok_or(NO_ADDRESS)?,
            vault_a: self.vault_a,
            vault_b: self.vault_b,
            mint_a: self.mint_a,
            mint_b: self.mint_b,
        })
    }
}

/// The asset index and the mint an asset config account names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScorchAssetConfig {
    /// The asset's entry in the oracle. Of a pair's two assets, side A is the
    /// one with the larger index on every pair live on 2026-12-08.
    pub asset_index: u16,
    pub mint: Pubkey,
}

impl ScorchAssetConfig {
    /// Reads an asset config account's data. Refuses another size or tag.
    pub fn decode(data: &[u8]) -> Result<Self, BuildError> {
        if data.len() != ASSET_CONFIG_SIZE || data.first() != Some(&ASSET_CONFIG_TAG) {
            return Err(BuildError::UnsupportedPoolState { market: MARKET, reason: "not a Scorch asset config account" });
        }
        Ok(Self { asset_index: read_u16(data, OFF_CONFIG_INDEX)?, mint: read_key(data, OFF_CONFIG_MINT)? })
    }
}

/// The pair config of two mints in the pair's order: the PDA
/// `["pair_config", mint_a, mint_b, "v0"]` of [`SCORCH_PRICING`].
pub fn pair_address(mint_a: &Pubkey, mint_b: &Pubkey) -> Option<Pubkey> {
    Pubkey::try_find_program_address(&[b"pair_config", mint_a.as_ref(), mint_b.as_ref(), VERSION_SEED], &SCORCH_PRICING)
        .map(|(address, _)| address)
}

/// A mint's asset config: the PDA `["asset_config", mint, "v0"]` of
/// [`SCORCH_PRICING`].
pub fn asset_config_address(mint: &Pubkey) -> Option<Pubkey> {
    Pubkey::try_find_program_address(&[b"asset_config", mint.as_ref(), VERSION_SEED], &SCORCH_PRICING).map(|(address, _)| address)
}

/// A mint's vault: the associated token account of [`SCORCH_AUTHORITY`] under
/// the mint's token program. One vault serves every pair of the mint.
pub fn vault_address(mint: &Pubkey, token_program: &Pubkey) -> Option<Pubkey> {
    Pubkey::try_find_program_address(&[SCORCH_AUTHORITY.as_ref(), token_program.as_ref(), mint.as_ref()], &SPL_ATA_PROGRAM)
        .map(|(address, _)| address)
}

fn read_key(data: &[u8], at: usize) -> Result<Pubkey, BuildError> {
    let bytes: [u8; 32] = data
        .get(at..at.saturating_add(32))
        .and_then(|slice| slice.try_into().ok())
        .ok_or(BuildError::UnsupportedPoolState { market: MARKET, reason: "account too short" })?;
    Ok(Pubkey::new_from_array(bytes))
}

fn read_u16(data: &[u8], at: usize) -> Result<u16, BuildError> {
    let bytes: [u8; 2] = data
        .get(at..at.saturating_add(2))
        .and_then(|slice| slice.try_into().ok())
        .ok_or(BuildError::UnsupportedPoolState { market: MARKET, reason: "account too short" })?;
    Ok(u16::from_le_bytes(bytes))
}

pub(super) fn append(out: &mut Vec<AccountMeta>, accounts: ScorchAccounts) {
    push_w(out, accounts.pair);
    push_w(out, accounts.asset_config_a);
    push_w(out, accounts.asset_config_b);
    push_ro(out, SCORCH_ORACLE);
    push_w(out, accounts.vault_a);
    push_w(out, accounts.vault_b);
    push_ro(out, accounts.mint_a);
    push_ro(out, accounts.mint_b);
    push_ro(out, SCORCH_AUTHORITY);
    push_ro(out, SCORCH);
    push_ro(out, SCORCH_PRICING);
    push_ro(out, DFLOW);
    push_ro(out, DFLOW_EVENT_AUTHORITY);
    push_ro(out, SYSVAR_INSTRUCTIONS);
    push_ro(out, SPL_ATA_PROGRAM);
    push_ro(out, SPL_TOKEN_2022);
    push_ro(out, SYSTEM_PROGRAM);
}
