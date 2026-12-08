//! Deriverse, market ID 38.
//!
//! A spot instrument trades an asset (side A) against a currency (side B) on
//! one constant-product pool and one limit-order book. Three instruments were
//! live on 2026-12-08, each against USDC: SOL, USDT and cbBTC.
//!
//! The instrument, both trees, both order lists, the lines and the client
//! infos are PDAs of the instrument's two token ids ([`spot_address`]). The
//! mints and the maps account are fields of the instrument account
//! ([`DeriverseInstrument::decode`]). Each mint has one vault, shared by every
//! instrument: it is a field of the mint's token state account
//! ([`token_state_address`], [`DeriverseTokenState::decode`]). The decoders
//! take bytes the caller fetched; they perform no RPC call, and the caller
//! checks that each account is owned by [`DERIVERSE`].

use solana_instruction::AccountMeta;
use solana_pubkey::Pubkey;

use crate::BuildError;

use super::{push_ro, push_w};

/// The Deriverse program (market 38).
pub const DERIVERSE: Pubkey = Pubkey::from_str_const("DRVSpZ2YUYYKgZP8XtLhAGtT1zYSCKzeHfb4DgRnrgqD");
/// Deriverse's authority: the program's PDA `["ndxnt"]`. It is a seed of every
/// PDA below. No account of the slice or of the swap is this address, so a
/// lookup table does not need it.
pub const DERIVERSE_AUTHORITY: Pubkey = Pubkey::from_str_const("5QLXhNtkVUEtCyzZ6C1iAavT2x6c6t6LdJcSwVnqWEii");

const MARKET: &str = "Deriverse";

/// The version in every account's header and in every PDA seed.
pub const VERSION: u32 = 1;
/// Account tags: the first `u32` of an account, and a seed of its PDA.
pub const TAG_TOKEN_STATE: u32 = 4;
pub const TAG_INSTRUMENT: u32 = 7;
pub const TAG_CLIENT_INFOS: u32 = 12;
pub const TAG_BIDS_TREE: u32 = 14;
pub const TAG_ASKS_TREE: u32 = 15;
pub const TAG_BID_ORDERS: u32 = 16;
pub const TAG_ASK_ORDERS: u32 = 17;
pub const TAG_LINES: u32 = 18;

/// Size of a live spot instrument account. Its header is the first
/// [`INSTRUMENT_HEADER_SIZE`] bytes.
pub const INSTRUMENT_SIZE: usize = 2344;
pub const INSTRUMENT_HEADER_SIZE: usize = 1064;
/// Size of a token state account.
pub const TOKEN_STATE_SIZE: usize = 88;

const OFF_TAG: usize = 0;
const OFF_VERSION: usize = 4;

const OFF_INSTRUMENT_ID: usize = 8;
const OFF_ASSET_TOKEN_ID: usize = 12;
const OFF_CURRENCY_TOKEN_ID: usize = 16;
const OFF_MAPS: usize = 352;
const OFF_ASSET_MINT: usize = 416;
const OFF_CURRENCY_MINT: usize = 448;

const OFF_TOKEN_MINT: usize = 8;
const OFF_TOKEN_VAULT: usize = 40;
const OFF_TOKEN_ID: usize = 72;

/// Accounts for Prism's Deriverse market (market 38).
///
/// [`DeriverseInstrument::accounts`] fills the six derived keys. The slice
/// carries no token program: Prism reads both from the instruction prefix.
/// Both mints must be SPL Token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeriverseAccounts {
    /// The spot PDA of [`TAG_INSTRUMENT`] ([`instrument_address`]).
    pub instrument: Pubkey,
    /// Side A. Instrument data offset 416.
    pub asset_mint: Pubkey,
    /// Side B. Instrument data offset 448.
    pub currency_mint: Pubkey,
    /// The asset's vault: offset 40 of the asset mint's token state account.
    pub asset_vault: Pubkey,
    /// The currency's vault: offset 40 of the currency mint's token state account.
    pub currency_vault: Pubkey,
    /// The spot PDA of [`TAG_BIDS_TREE`].
    pub bids_tree: Pubkey,
    /// The spot PDA of [`TAG_BID_ORDERS`].
    pub bid_orders: Pubkey,
    /// The spot PDA of [`TAG_ASKS_TREE`].
    pub asks_tree: Pubkey,
    /// The spot PDA of [`TAG_ASK_ORDERS`].
    pub ask_orders: Pubkey,
    /// The spot PDA of [`TAG_LINES`].
    pub lines: Pubkey,
    /// Instrument data offset 352.
    pub maps: Pubkey,
    /// The spot PDA of [`TAG_CLIENT_INFOS`].
    pub client_infos: Pubkey,
}

/// What an instrument account names: its id, its two token ids, its mints and
/// its maps account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeriverseInstrument {
    pub instrument_id: u32,
    pub asset_token_id: u32,
    pub currency_token_id: u32,
    pub asset_mint: Pubkey,
    pub currency_mint: Pubkey,
    pub maps: Pubkey,
}

/// What a mint's token state account names: the mint, its vault and its token id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeriverseTokenState {
    pub mint: Pubkey,
    pub vault: Pubkey,
    pub token_id: u32,
}

fn refuse(reason: &'static str) -> BuildError {
    BuildError::UnsupportedPoolState { market: MARKET, reason }
}

fn read_u32(data: &[u8], at: usize) -> Option<u32> {
    let bytes: [u8; 4] = data.get(at..at.checked_add(4)?)?.try_into().ok()?;
    Some(u32::from_le_bytes(bytes))
}

fn read_key(data: &[u8], at: usize) -> Option<Pubkey> {
    let bytes: [u8; 32] = data.get(at..at.checked_add(32)?)?.try_into().ok()?;
    Some(Pubkey::new_from_array(bytes))
}

fn has_header(data: &[u8], tag: u32) -> bool {
    read_u32(data, OFF_TAG) == Some(tag) && read_u32(data, OFF_VERSION) == Some(VERSION)
}

impl DeriverseInstrument {
    /// Reads an instrument account's data. Refuses another tag or version, or
    /// data shorter than the header.
    pub fn decode(data: &[u8]) -> Result<Self, BuildError> {
        if data.len() < INSTRUMENT_HEADER_SIZE || !has_header(data, TAG_INSTRUMENT) {
            return Err(refuse("not a Deriverse instrument account"));
        }
        let short = || refuse("instrument account too short");
        Ok(Self {
            instrument_id: read_u32(data, OFF_INSTRUMENT_ID).ok_or_else(short)?,
            asset_token_id: read_u32(data, OFF_ASSET_TOKEN_ID).ok_or_else(short)?,
            currency_token_id: read_u32(data, OFF_CURRENCY_TOKEN_ID).ok_or_else(short)?,
            asset_mint: read_key(data, OFF_ASSET_MINT).ok_or_else(short)?,
            currency_mint: read_key(data, OFF_CURRENCY_MINT).ok_or_else(short)?,
            maps: read_key(data, OFF_MAPS).ok_or_else(short)?,
        })
    }

    /// The instrument's own address, from its token ids.
    pub fn address(&self) -> Option<Pubkey> {
        instrument_address(self.asset_token_id, self.currency_token_id)
    }

    /// The slice of the instrument at `instrument`, with the trees, the order
    /// lists, the lines and the client infos derived. The vaults come from the
    /// two mints' token state accounts.
    pub fn accounts(&self, instrument: Pubkey, asset_vault: Pubkey, currency_vault: Pubkey) -> Result<DeriverseAccounts, BuildError> {
        let spot = |tag: u32| {
            spot_address(tag, self.asset_token_id, self.currency_token_id).ok_or_else(|| refuse("no address for a spot account of this instrument"))
        };
        Ok(DeriverseAccounts {
            instrument,
            asset_mint: self.asset_mint,
            currency_mint: self.currency_mint,
            asset_vault,
            currency_vault,
            bids_tree: spot(TAG_BIDS_TREE)?,
            bid_orders: spot(TAG_BID_ORDERS)?,
            asks_tree: spot(TAG_ASKS_TREE)?,
            ask_orders: spot(TAG_ASK_ORDERS)?,
            lines: spot(TAG_LINES)?,
            maps: self.maps,
            client_infos: spot(TAG_CLIENT_INFOS)?,
        })
    }

    /// [`Self::accounts`] with the vaults read from the two decoded token
    /// states. Refuses a token state of another mint or token id.
    pub fn accounts_with_token_states(
        &self,
        instrument: Pubkey,
        asset: &DeriverseTokenState,
        currency: &DeriverseTokenState,
    ) -> Result<DeriverseAccounts, BuildError> {
        if asset.mint != self.asset_mint || asset.token_id != self.asset_token_id {
            return Err(refuse("the asset token state is not the instrument's"));
        }
        if currency.mint != self.currency_mint || currency.token_id != self.currency_token_id {
            return Err(refuse("the currency token state is not the instrument's"));
        }
        self.accounts(instrument, asset.vault, currency.vault)
    }
}

impl DeriverseTokenState {
    /// Reads a token state account's data. Refuses another tag or version, or
    /// data shorter than [`TOKEN_STATE_SIZE`].
    pub fn decode(data: &[u8]) -> Result<Self, BuildError> {
        if data.len() < TOKEN_STATE_SIZE || !has_header(data, TAG_TOKEN_STATE) {
            return Err(refuse("not a Deriverse token state account"));
        }
        let short = || refuse("token state account too short");
        Ok(Self {
            mint: read_key(data, OFF_TOKEN_MINT).ok_or_else(short)?,
            vault: read_key(data, OFF_TOKEN_VAULT).ok_or_else(short)?,
            token_id: read_u32(data, OFF_TOKEN_ID).ok_or_else(short)?,
        })
    }
}

/// A spot account of a pair of token ids: the program's PDA of two seeds, the
/// 16 bytes `[VERSION, tag, asset_token_id, currency_token_id]` (each a `u32`,
/// little endian) and [`DERIVERSE_AUTHORITY`].
pub fn spot_address(tag: u32, asset_token_id: u32, currency_token_id: u32) -> Option<Pubkey> {
    let mut seed = [0u8; 16];
    let words = [VERSION, tag, asset_token_id, currency_token_id];
    for (chunk, word) in seed.chunks_exact_mut(4).zip(words) {
        chunk.copy_from_slice(&word.to_le_bytes());
    }
    Pubkey::try_find_program_address(&[&seed, DERIVERSE_AUTHORITY.as_ref()], &DERIVERSE).map(|(address, _)| address)
}

/// The instrument of a pair of token ids: the spot PDA of [`TAG_INSTRUMENT`].
pub fn instrument_address(asset_token_id: u32, currency_token_id: u32) -> Option<Pubkey> {
    spot_address(TAG_INSTRUMENT, asset_token_id, currency_token_id)
}

/// A mint's token state account: the program's PDA of two seeds, the 32 bytes
/// made of the mint's first 28 bytes then [`VERSION`] (`u32`, little endian),
/// and [`DERIVERSE_AUTHORITY`].
pub fn token_state_address(mint: &Pubkey) -> Option<Pubkey> {
    let mut seed = mint.to_bytes();
    let (_, tail) = seed.split_at_mut(28);
    tail.copy_from_slice(&VERSION.to_le_bytes());
    Pubkey::try_find_program_address(&[&seed, DERIVERSE_AUTHORITY.as_ref()], &DERIVERSE).map(|(address, _)| address)
}

pub(super) fn append(out: &mut Vec<AccountMeta>, accounts: DeriverseAccounts) {
    push_w(out, accounts.instrument);
    push_ro(out, accounts.asset_mint);
    push_ro(out, accounts.currency_mint);
    push_w(out, accounts.asset_vault);
    push_w(out, accounts.currency_vault);
    push_w(out, accounts.bids_tree);
    push_w(out, accounts.bid_orders);
    push_w(out, accounts.asks_tree);
    push_w(out, accounts.ask_orders);
    push_w(out, accounts.lines);
    push_w(out, accounts.maps);
    push_w(out, accounts.client_infos);
    push_ro(out, DERIVERSE);
}
