//! Archer, market ID 33.
//!
//! An exchange of maker books. A market account holds the mints, the vaults,
//! the lot sizes and the fees, but no liquidity: each maker owns a
//! `MakerBook` of up to 16 bid and 16 ask levels, and a swap matches the books
//! it names. Side A is the market's base mint, side B its quote mint.
//!
//! The slot names the market and up to [`MAX_BOOKS`] books. The market's
//! `MakerRegistry` ([`maker_registry_address`]) lists its seated books; pick
//! from them with [`select_maker_books`], then build the slot with
//! [`ArcherMarket::accounts`]. The decoders take bytes the caller fetched;
//! they perform no RPC call, and the caller checks that each account is owned
//! by [`ARCHER`].
//!
//! Prism fails the whole instruction, not just the pool, on a book slot that
//! names an account other than a 776-byte `MakerBook` of this market owned by
//! Archer. [`select_maker_books`] never returns such a book, but a book closed
//! between the read and the transaction has the same effect: refresh the
//! choice regularly.

use solana_instruction::AccountMeta;
use solana_pubkey::Pubkey;

use crate::BuildError;

use super::{push_ro, push_w};

pub const ARCHER: Pubkey = Pubkey::from_str_const("Archer8kgiavM61GyusMzaaS2ft5sALtNsD1HxkUPMhy");

const MARKET: &str = "Archer";

/// Book slots in the account slice.
pub const MAX_BOOKS: usize = 4;
/// Levels per book side.
pub const LEVELS: usize = 16;

/// `MarketStateHeader` size and discriminator.
pub const MARKET_SIZE: usize = 272;
pub const MARKET_DISCRIMINATOR: [u8; 8] = *b"ACHRMKT1";
/// `MakerBook` size and discriminator. A book of the older 712-byte layout
/// fails the swap.
pub const BOOK_SIZE: usize = 776;
pub const BOOK_DISCRIMINATOR: [u8; 8] = *b"ACHRMKR1";
/// `MakerRegistry` size and discriminator.
pub const REGISTRY_SIZE: usize = 2_128;
pub const REGISTRY_DISCRIMINATOR: [u8; 8] = *b"ACHRREG1";
/// Capacity of the registry's book list.
pub const REGISTRY_CAPACITY: usize = 64;

/// `MarketStateHeader.status`: the only status that trades.
pub const MARKET_STATUS_ACTIVE: u8 = 0;
/// `MakerBook.status`: active. Other statuses are skipped by the swap.
pub const BOOK_STATUS_ACTIVE: u8 = 1;
/// `MakerBook.kind`: a market-maker book (levels are offsets from a moving
/// mid).
pub const BOOK_KIND_MARKET_MAKER: u8 = 0;
/// `MakerBook.kind`: a limit-order book (absolute prices, mid 0).
pub const BOOK_KIND_LIMIT_ORDER: u8 = 1;

/// [`select_maker_books`] keeps a book whose best bid or best ask is within
/// this many basis points of the touch on that side.
pub const NEAR_TOUCH_BPS: u64 = 100;
/// [`select_maker_books`] keeps an expired book for this many slots past its
/// expiry (30 s), since a market-maker book expires within seconds and is
/// requoted continuously; the swap skips it while it is expired.
pub const EXPIRY_GRACE_SLOTS: u64 = 150;

const OFF_BASE_MINT: usize = 40;
const OFF_QUOTE_MINT: usize = 72;
const OFF_BASE_VAULT: usize = 104;
const OFF_QUOTE_VAULT: usize = 136;
const OFF_BASE_ATOMS_PER_LOT: usize = 200;
const OFF_QUOTE_ATOMS_PER_LOT: usize = 208;
const OFF_TICK_SIZE: usize = 216;
const OFF_RAW_BASE_UNITS: usize = 224;
const OFF_MAKER_FEE_PPM: usize = 248;
const OFF_TAKER_FEE_PPM: usize = 252;
const OFF_BASE_DECIMALS: usize = 256;
const OFF_STATUS: usize = 258;

const BOOK_OFF_MAKER: usize = 8;
const BOOK_OFF_MARKET: usize = 40;
const BOOK_OFF_MID: usize = 104;
const BOOK_OFF_STATUS: usize = 160;
const BOOK_OFF_KIND: usize = 164;
const BOOK_OFF_TICK_NUM: usize = 184;
const BOOK_OFF_TICK_DEN: usize = 192;
const BOOK_OFF_BIDS: usize = 200;
const BOOK_OFF_ASKS: usize = 456;
const BOOK_OFF_LAST_UPDATED_SLOT: usize = 712;
const BOOK_OFF_EXPIRY: usize = 720;
const LEVEL_SIZE: usize = 16;

const REGISTRY_OFF_MARKET: usize = 8;
const REGISTRY_OFF_NUM_MAKERS: usize = 72;
const REGISTRY_OFF_MAKERS: usize = 80;

/// Pool-specific accounts of an Archer slot. Build it with
/// [`ArcherMarket::accounts`], or fill it from the caller's own index.
///
/// The slice carries no token program: Prism takes both from the instruction
/// prefix (`FindArbParams.base` and `route_mints`), so each mint's entry there
/// must name the mint's owner program. Prism reads no trade on a market whose
/// quote mint is a Token-2022 mint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArcherAccounts {
    /// The `MarketStateHeader` account.
    pub market: Pubkey,
    pub base_vault: Pubkey,
    pub quote_vault: Pubkey,
    pub base_mint: Pubkey,
    pub quote_mint: Pubkey,
    /// `MakerBook` accounts of this market, in any order. `None` emits the
    /// Archer program id read-only. Never name a book of another market or of
    /// the 712-byte layout: Prism fails the instruction.
    pub maker_books: [Option<Pubkey>; MAX_BOOKS],
}

/// Why Prism leaves an Archer market out, as far as the market account shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArcherSkip {
    /// The market is paused, closed or frozen.
    NotActive,
    /// A positive maker fee, or a maker rebate over the taker fee.
    UnsupportedFees,
    /// A zero lot size, tick or unit, or lot sizes whose tick does not convert
    /// to whole quote lots.
    UnsupportedParams,
    /// No book of the market is near the touch: the slot would trade nothing.
    NoBook,
}

impl ArcherSkip {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NotActive => "market is not active",
            Self::UnsupportedFees => "unsupported maker fee",
            Self::UnsupportedParams => "unsupported lot or tick parameters",
            Self::NoBook => "no maker book near the touch",
        }
    }
}

/// The fields of an Archer `MarketStateHeader` a client needs to build its
/// slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArcherMarket {
    pub base_mint: Pubkey,
    pub quote_mint: Pubkey,
    pub base_vault: Pubkey,
    pub quote_vault: Pubkey,
    pub base_atoms_per_base_lot: u64,
    pub quote_atoms_per_quote_lot: u64,
    pub tick_size_in_quote_atoms_per_base_unit: u64,
    pub raw_base_units_per_base_unit: u64,
    pub base_decimals: u8,
    pub maker_fee_ppm: i32,
    pub taker_fee_ppm: i32,
    /// 0 active, 1 paused, 2 closed, 3 frozen.
    pub status: u8,
}

impl ArcherMarket {
    /// Decodes a `MarketStateHeader` account's data.
    pub fn decode(data: &[u8]) -> Result<Self, BuildError> {
        if data.len() < MARKET_SIZE || read::<8>(data, 0)? != MARKET_DISCRIMINATOR {
            return Err(BuildError::InvalidPoolData { market: MARKET });
        }
        Ok(Self {
            base_mint: read_pubkey(data, OFF_BASE_MINT)?,
            quote_mint: read_pubkey(data, OFF_QUOTE_MINT)?,
            base_vault: read_pubkey(data, OFF_BASE_VAULT)?,
            quote_vault: read_pubkey(data, OFF_QUOTE_VAULT)?,
            base_atoms_per_base_lot: read_u64(data, OFF_BASE_ATOMS_PER_LOT)?,
            quote_atoms_per_quote_lot: read_u64(data, OFF_QUOTE_ATOMS_PER_LOT)?,
            tick_size_in_quote_atoms_per_base_unit: read_u64(data, OFF_TICK_SIZE)?,
            raw_base_units_per_base_unit: read_u64(data, OFF_RAW_BASE_UNITS)?,
            base_decimals: read::<1>(data, OFF_BASE_DECIMALS)?[0],
            maker_fee_ppm: i32::from_le_bytes(read(data, OFF_MAKER_FEE_PPM)?),
            taker_fee_ppm: i32::from_le_bytes(read(data, OFF_TAKER_FEE_PPM)?),
            status: read::<1>(data, OFF_STATUS)?[0],
        })
    }

    /// The reason Prism leaves this market out, or `None` when the market
    /// account shows none.
    ///
    /// Not visible here, and still left out by Prism: a Token-2022 mint with
    /// an active transfer fee or hook, `NonTransferable`, or a paused mint
    /// (read the mint accounts).
    pub fn skip_reason(&self) -> Option<ArcherSkip> {
        let rebate_over_fee = self
            .maker_fee_ppm
            .checked_neg()
            .is_none_or(|rebate| rebate > self.taker_fee_ppm);
        if self.status != MARKET_STATUS_ACTIVE {
            Some(ArcherSkip::NotActive)
        } else if !self.params_supported() {
            Some(ArcherSkip::UnsupportedParams)
        } else if self.maker_fee_ppm > 0 || rebate_over_fee {
            Some(ArcherSkip::UnsupportedFees)
        } else {
            None
        }
    }

    /// Builds the slot's accounts for the market at address `market` and the
    /// books of [`select_maker_books`] (or the caller's own choice).
    ///
    /// Returns [`BuildError::UnsupportedPoolState`] for a market Prism leaves
    /// out ([`Self::skip_reason`]) or a slot that names no book, so the caller
    /// does not spend 10 accounts on a dead slot.
    pub fn accounts(&self, market: Pubkey, maker_books: [Option<Pubkey>; MAX_BOOKS]) -> Result<ArcherAccounts, BuildError> {
        let reason = match self.skip_reason() {
            Some(reason) => Some(reason),
            None if maker_books.iter().all(|book| book.is_none_or(|book| book == ARCHER)) => Some(ArcherSkip::NoBook),
            None => None,
        };
        if let Some(reason) = reason {
            return Err(BuildError::UnsupportedPoolState {
                market: MARKET,
                reason: reason.as_str(),
            });
        }
        Ok(ArcherAccounts {
            market,
            base_vault: self.base_vault,
            quote_vault: self.quote_vault,
            base_mint: self.base_mint,
            quote_mint: self.quote_mint,
            maker_books,
        })
    }

    /// Nonzero lot sizes, tick and unit, and one base lot at one tick is a
    /// whole number of quote lots (the program's own market invariant).
    fn params_supported(&self) -> bool {
        let Some(base_atoms_per_unit) = 10u128
            .checked_pow(u32::from(self.base_decimals))
            .and_then(|unit| unit.checked_mul(u128::from(self.raw_base_units_per_base_unit)))
        else {
            return false;
        };
        let num = u128::from(self.base_atoms_per_base_lot).saturating_mul(u128::from(self.tick_size_in_quote_atoms_per_base_unit));
        let den = base_atoms_per_unit.saturating_mul(u128::from(self.quote_atoms_per_quote_lot));
        self.base_atoms_per_base_lot != 0
            && self.tick_size_in_quote_atoms_per_base_unit != 0
            && den != 0
            && num.checked_rem(den) == Some(0)
    }
}

/// The books a `MakerRegistry` account lists, in registry order, repeats left
/// out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArcherMakerRegistry {
    pub market: Pubkey,
    pub maker_books: Vec<Pubkey>,
}

impl ArcherMakerRegistry {
    /// Decodes a `MakerRegistry` account's data.
    pub fn decode(data: &[u8]) -> Result<Self, BuildError> {
        if data.len() < REGISTRY_SIZE || read::<8>(data, 0)? != REGISTRY_DISCRIMINATOR {
            return Err(BuildError::InvalidPoolData { market: MARKET });
        }
        let count = usize::from(read::<1>(data, REGISTRY_OFF_NUM_MAKERS)?[0]).min(REGISTRY_CAPACITY);
        let mut maker_books: Vec<Pubkey> = Vec::with_capacity(count);
        for index in 0..count {
            let offset = index
                .checked_mul(32)
                .and_then(|offset| offset.checked_add(REGISTRY_OFF_MAKERS))
                .ok_or(BuildError::InvalidPoolData { market: MARKET })?;
            let book = read_pubkey(data, offset)?;
            if !maker_books.contains(&book) {
                maker_books.push(book);
            }
        }
        Ok(Self {
            market: read_pubkey(data, REGISTRY_OFF_MARKET)?,
            maker_books,
        })
    }
}

/// One level of a book side, as stored: a size in base lots at a price offset
/// in ticks from the book's mid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ArcherLevel {
    pub size_in_base_lots: u64,
    pub price_offset_ticks: i64,
}

/// The fields of a `MakerBook` account a client needs to choose the books of a
/// slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArcherMakerBook {
    pub maker: Pubkey,
    pub market: Pubkey,
    /// The mid in ticks: a level's price is `mid + offset`. 0 for a
    /// limit-order book.
    pub mid_price_ticks: u64,
    /// 1 active, 2 suspended.
    pub status: u8,
    /// [`BOOK_KIND_MARKET_MAKER`] or [`BOOK_KIND_LIMIT_ORDER`].
    pub kind: u8,
    pub tick_conversion_num: u64,
    pub tick_conversion_den: u64,
    pub bids: [ArcherLevel; LEVELS],
    pub asks: [ArcherLevel; LEVELS],
    pub last_updated_slot: u64,
    /// 0: never expires.
    pub expiry_in_slots: u64,
}

impl ArcherMakerBook {
    /// Decodes a `MakerBook` account's data. A book of the older 712-byte
    /// layout is refused.
    pub fn decode(data: &[u8]) -> Result<Self, BuildError> {
        if data.len() < BOOK_SIZE || read::<8>(data, 0)? != BOOK_DISCRIMINATOR {
            return Err(BuildError::InvalidPoolData { market: MARKET });
        }
        let mut bids = [ArcherLevel::default(); LEVELS];
        let mut asks = [ArcherLevel::default(); LEVELS];
        for (side, start) in [(&mut bids, BOOK_OFF_BIDS), (&mut asks, BOOK_OFF_ASKS)] {
            for (level, offset) in side.iter_mut().zip((start..).step_by(LEVEL_SIZE)) {
                level.size_in_base_lots = read_u64(data, offset)?;
                level.price_offset_ticks = i64::from_le_bytes(read(data, offset.saturating_add(8))?);
            }
        }
        Ok(Self {
            maker: read_pubkey(data, BOOK_OFF_MAKER)?,
            market: read_pubkey(data, BOOK_OFF_MARKET)?,
            mid_price_ticks: read_u64(data, BOOK_OFF_MID)?,
            status: read::<1>(data, BOOK_OFF_STATUS)?[0],
            kind: read::<1>(data, BOOK_OFF_KIND)?[0],
            tick_conversion_num: read_u64(data, BOOK_OFF_TICK_NUM)?,
            tick_conversion_den: read_u64(data, BOOK_OFF_TICK_DEN)?,
            bids,
            asks,
            last_updated_slot: read_u64(data, BOOK_OFF_LAST_UPDATED_SLOT)?,
            expiry_in_slots: read_u64(data, BOOK_OFF_EXPIRY)?,
        })
    }

    /// The absolute prices in ticks of a side's active levels, in stored
    /// order. A level of size 0, or at a price of 0 or less, is not active.
    pub fn prices(&self, bid: bool) -> impl Iterator<Item = u64> + '_ {
        let side = if bid { &self.bids } else { &self.asks };
        let mid = i64::try_from(self.mid_price_ticks).ok();
        side.iter().filter(|level| level.size_in_base_lots > 0).filter_map(move |level| {
            mid?.checked_add(level.price_offset_ticks)
                .filter(|price| *price > 0)
                .and_then(|price| u64::try_from(price).ok())
        })
    }

    /// The highest active bid in ticks.
    pub fn best_bid(&self) -> Option<u64> {
        self.prices(true).max()
    }

    /// The lowest active ask in ticks.
    pub fn best_ask(&self) -> Option<u64> {
        self.prices(false).min()
    }

    /// Prism refuses a pool that names this book whatever its status: a
    /// fractional tick conversion, or a side whose active levels are not
    /// strictly sorted (bids down, asks up).
    pub fn refused(&self) -> bool {
        let fractional = self.tick_conversion_num.checked_rem(self.tick_conversion_den) != Some(0);
        let unsorted = |bid: bool| {
            let mut prices = self.prices(bid);
            let Some(mut last) = prices.next() else {
                return false;
            };
            prices.any(|price| {
                let out_of_order = if bid { price >= last } else { price <= last };
                last = price;
                out_of_order
            })
        };
        fractional || unsorted(true) || unsorted(false)
    }

    /// Expired at `current_slot` for longer than [`EXPIRY_GRACE_SLOTS`].
    pub fn long_expired(&self, current_slot: u64) -> bool {
        self.expiry_in_slots > 0
            && current_slot.saturating_sub(self.last_updated_slot) >= self.expiry_in_slots.saturating_add(EXPIRY_GRACE_SLOTS)
    }
}

/// Chooses up to [`MAX_BOOKS`] books of `market` near the touch, from the
/// decoded books the caller read (usually every book of the market's
/// registry). The result goes to [`ArcherMarket::accounts`].
///
/// A book is a candidate when it belongs to `market`, Prism does not refuse
/// it ([`ArcherMakerBook::refused`]), it is active, has an active level, and
/// is not expired for longer than [`EXPIRY_GRACE_SLOTS`] at `current_slot`.
/// The touch is the best bid and best ask over the candidates. A book is kept
/// when its best bid or best ask is within [`NEAR_TOUCH_BPS`] of the touch on
/// that side. Slots go to the kept books by side, alternating bid and ask,
/// each side nearest first (market-maker books first at one price, then the
/// caller's order), so both directions are live whenever the books quote both
/// sides.
///
/// A swap skips a book that is expired, quoted before the cluster's last
/// restart, or unable to fund its deferred quote rebalance, so naming one only
/// costs its account.
pub fn select_maker_books(market: &Pubkey, books: &[(Pubkey, ArcherMakerBook)], current_slot: u64) -> [Option<Pubkey>; MAX_BOOKS] {
    let mut out = [None; MAX_BOOKS];
    let candidate = |(address, book): &&(Pubkey, ArcherMakerBook)| {
        *address != ARCHER
            && book.market == *market
            && book.status == BOOK_STATUS_ACTIVE
            && !book.refused()
            && !book.long_expired(current_slot)
            && (book.best_bid().is_some() || book.best_ask().is_some())
    };
    let touch_bid = books.iter().filter(candidate).filter_map(|(_, book)| book.best_bid()).max();
    let touch_ask = books.iter().filter(candidate).filter_map(|(_, book)| book.best_ask()).min();
    // Each side's books within the band, nearest first: (gap in ticks, kind rank, caller order).
    let side = |bid: bool| {
        let mut ranked: Vec<(u64, bool, usize, Pubkey)> = books
            .iter()
            .enumerate()
            .filter(|(_, entry)| candidate(entry))
            .filter_map(|(order, (address, book))| {
                let (touch, best) = if bid { (touch_bid?, book.best_bid()?) } else { (touch_ask?, book.best_ask()?) };
                let gap = touch.abs_diff(best);
                let within = u128::from(gap).saturating_mul(10_000) <= u128::from(touch).saturating_mul(u128::from(NEAR_TOUCH_BPS));
                within.then_some((gap, book.kind != BOOK_KIND_MARKET_MAKER, order, *address))
            })
            .collect();
        ranked.sort_unstable();
        ranked.into_iter().map(|(_, _, _, address)| address).collect::<Vec<_>>()
    };
    let (bids, asks) = (side(true), side(false));
    // Bid and ask ranks interleaved; a side that runs out leaves the rest to the other.
    let interleaved = (0..bids.len().max(asks.len())).flat_map(|rank| [bids.get(rank), asks.get(rank)].into_iter().flatten());
    let mut taken = 0usize;
    for address in interleaved {
        if out.contains(&Some(*address)) {
            continue;
        }
        let Some(slot) = out.get_mut(taken) else {
            break;
        };
        *slot = Some(*address);
        taken = taken.saturating_add(1);
    }
    out
}

/// The `MakerRegistry` PDA of a market: `["maker_registry", market]`.
pub fn maker_registry_address(market: Pubkey) -> Result<Pubkey, BuildError> {
    pda(&[b"maker_registry", market.as_ref()])
}

/// The `MakerBook` PDA of a maker on a market: `["maker", market, maker]`.
pub fn maker_book_address(market: Pubkey, maker: Pubkey) -> Result<Pubkey, BuildError> {
    pda(&[b"maker", market.as_ref(), maker.as_ref()])
}

fn pda(seeds: &[&[u8]]) -> Result<Pubkey, BuildError> {
    Pubkey::try_find_program_address(seeds, &ARCHER)
        .map(|(address, _)| address)
        .ok_or(BuildError::AddressDerivationFailed { market: MARKET })
}

fn read<const N: usize>(data: &[u8], offset: usize) -> Result<[u8; N], BuildError> {
    offset
        .checked_add(N)
        .and_then(|end| data.get(offset..end))
        .and_then(|bytes| <[u8; N]>::try_from(bytes).ok())
        .ok_or(BuildError::InvalidPoolData { market: MARKET })
}

fn read_u64(data: &[u8], offset: usize) -> Result<u64, BuildError> {
    read(data, offset).map(u64::from_le_bytes)
}

fn read_pubkey(data: &[u8], offset: usize) -> Result<Pubkey, BuildError> {
    read(data, offset).map(Pubkey::new_from_array)
}

/// A book is writable; the program-id placeholder is read-only, since a
/// writable program id would write-lock the Archer program.
fn push_book(out: &mut Vec<AccountMeta>, key: Option<Pubkey>) {
    match key {
        Some(key) if key != ARCHER => push_w(out, key),
        _ => push_ro(out, ARCHER),
    }
}

pub(super) fn append(out: &mut Vec<AccountMeta>, accounts: ArcherAccounts) {
    push_w(out, accounts.market);
    push_w(out, accounts.base_vault);
    push_w(out, accounts.quote_vault);
    push_ro(out, accounts.base_mint);
    push_ro(out, accounts.quote_mint);
    push_ro(out, ARCHER);
    for book in accounts.maker_books {
        push_book(out, book);
    }
}
