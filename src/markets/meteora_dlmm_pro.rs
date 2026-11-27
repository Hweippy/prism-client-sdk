//! Meteora DLMM Pro, market ID 31.
//!
//! Despite its name, DLMM Pro is a concentrated-liquidity pool, not a bin pool:
//! a sqrt price, ticks, sparse tick arrays of 128 tick slots, and a 1,024-bit
//! tick-array bitmap inside the pool account. Nothing of the Meteora DLMM
//! bin-array logic applies.
//!
//! Unlike the other markets, the whole account slice follows from the pool
//! account alone, so this module also decodes it:
//! [`MeteoraDlmmProPool::decode`] reads the pool, and
//! [`MeteoraDlmmProPool::accounts`] derives the slice, tick arrays included.
//! The decoder takes bytes the caller fetched; it performs no RPC call.

use solana_instruction::AccountMeta;
use solana_pubkey::Pubkey;

use crate::{constants::SPL_MEMO, BuildError};

use super::{push_ro, push_w};

pub const METEORA_DLMM_PRO: Pubkey = Pubkey::from_str_const("dPro1D5wiqnGMH8vMDG23jh35btTHoWdyqXjqkqxe8n");
pub(crate) const METEORA_DLMM_PRO_POOL_AUTHORITY: Pubkey =
    Pubkey::from_str_const("FSUXyUKbTJ4A5Ccz5M6Uo4J2myc3RsDKTPU9vZwyeXru");
pub(crate) const METEORA_DLMM_PRO_EVENT_AUTHORITY: Pubkey =
    Pubkey::from_str_const("6D8NF9HL6eTrheURXz9fLvrL1L7Uzfy5JAA2bCAUEN13");

const MARKET: &str = "MeteoraDlmmPro";

/// Anchor discriminator of the DLMM Pro `Pool` account.
pub const POOL_DISCRIMINATOR: [u8; 8] = [241, 154, 109, 4, 17, 177, 109, 188];
/// The `Pool` account without its extension tail. Pools with the
/// liquidity-mining extension are longer.
pub const POOL_MIN_SIZE: usize = 8 + 640;
/// Tick slots per tick array.
pub const TICKS_PER_ARRAY: i32 = 128;
/// Tick-array slots in the account slice.
pub const TICK_ARRAY_SLOTS: usize = 3;

/// `Pool.extensions` bit: liquidity mining. Prism trades these pools.
pub const EXTENSION_LIQUIDITY_MINING: u8 = 1 << 0;
/// `Pool.extensions` bit: activation access. Prism leaves these pools out.
pub const EXTENSION_ACTIVATION_ACCESS: u8 = 1 << 1;
/// `Pool.pool_status` bit: swaps are disabled.
pub const STATUS_SWAP_DISABLED: u16 = 1 << 0;

const OFF_TOKEN_X_MINT: usize = 8;
const OFF_TOKEN_Y_MINT: usize = 40;
const OFF_RESERVE_X: usize = 72;
const OFF_RESERVE_Y: usize = 104;
const OFF_BASE_FEE_MODE: usize = 168;
const OFF_LIQUIDITY: usize = 328;
const OFF_SQRT_PRICE: usize = 360;
const OFF_TICK_ARRAY_BITMAP: usize = 408;
const OFF_TICK_CURRENT: usize = 560;
const OFF_TICK_SPACING: usize = 564;
const OFF_POOL_STATUS: usize = 566;
const OFF_COLLECT_FEE_MODE: usize = 574;
const OFF_EXTENSIONS: usize = 575;
const OFF_BITMAP_EXTENSION_INITIALIZED: usize = 576;

/// The pool bitmap covers array indexes -512 to 511; bit `index + 512`.
const BITMAP_HALF: i32 = 512;
const BITMAP_LIMBS: usize = 16;
const MAX_TICK_ID: i32 = 443_636;
const MAX_BASE_FEE_MODE: u8 = 4;
const MAX_COLLECT_FEE_MODE: u8 = 1;

/// Pool-specific accounts of a DLMM Pro slot. Build it with
/// [`MeteoraDlmmProPool::accounts`], or fill it from the caller's own index.
///
/// The slice carries no token program: Prism takes both from the instruction
/// prefix (`FindArbParams.base` and `route_mints`), so each mint's entry there
/// must name the mint's owner program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeteoraDlmmProAccounts {
    pub pool: Pubkey,
    pub reserve_x: Pubkey,
    pub reserve_y: Pubkey,
    pub token_x_mint: Pubkey,
    pub token_y_mint: Pubkey,
    /// PDA `["oracle", pool]`.
    pub oracle: Pubkey,
    /// PDA `["bitmap", pool]` when the pool has an initialized bitmap
    /// extension. `None` emits the DLMM Pro program id read-only.
    pub tick_array_bitmap_extension: Option<Pubkey>,
    /// Tick arrays of the pool, in any order. `None` emits the DLMM Pro
    /// program id read-only. See [`MeteoraDlmmProPool::tick_array_indexes`]
    /// for the choice that keeps both swap directions live.
    pub tick_arrays: [Option<Pubkey>; TICK_ARRAY_SLOTS],
}

/// Why Prism leaves a DLMM Pro pool out, as far as the pool account shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeteoraDlmmProSkip {
    /// `pool_status` disables swaps.
    SwapsDisabled,
    /// An extension other than liquidity mining, such as activation access.
    UnsupportedExtension,
    /// An initialized bitmap extension at a tick spacing under 7, where tick
    /// arrays can sit past the pool's own bitmap.
    BitmapExtensionBelowSpacing7,
    /// Range liquidity of 2^64 or more.
    LiquidityTooLarge,
    /// A tick spacing of zero.
    ZeroTickSpacing,
    /// A collect fee mode Prism does not know.
    UnknownCollectFeeMode,
    /// A base fee mode Prism does not know.
    UnknownBaseFeeMode,
    /// The pool bitmap marks no tick array: Prism reads the pool but cannot
    /// trade it in either direction.
    NoLiquidity,
}

impl MeteoraDlmmProSkip {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SwapsDisabled => "swaps are disabled",
            Self::UnsupportedExtension => "unsupported pool extension",
            Self::BitmapExtensionBelowSpacing7 => "bitmap extension at a tick spacing under 7",
            Self::LiquidityTooLarge => "range liquidity of 2^64 or more",
            Self::ZeroTickSpacing => "tick spacing is zero",
            Self::UnknownCollectFeeMode => "unknown collect fee mode",
            Self::UnknownBaseFeeMode => "unknown base fee mode",
            Self::NoLiquidity => "no tick array holds liquidity",
        }
    }
}

/// The fields of a DLMM Pro `Pool` account a client needs to build its slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeteoraDlmmProPool {
    pub token_x_mint: Pubkey,
    pub token_y_mint: Pubkey,
    pub reserve_x: Pubkey,
    pub reserve_y: Pubkey,
    /// Range liquidity at the current tick.
    pub liquidity: u128,
    /// Q64.64 sqrt price.
    pub sqrt_price: u128,
    pub tick_current: i32,
    pub tick_spacing: u16,
    /// `PoolStatus` bits; see [`STATUS_SWAP_DISABLED`].
    pub pool_status: u16,
    /// 0 fixed, 1 and 2 the time schedulers, 3 and 4 the market-cap schedulers.
    pub base_fee_mode: u8,
    /// 0 fee on the output token, 1 fee in token Y.
    pub collect_fee_mode: u8,
    /// `PoolExtension` bits; see [`EXTENSION_LIQUIDITY_MINING`].
    pub extensions: u8,
    /// The pool has an initialized tick-array bitmap extension account.
    pub bitmap_extension_initialized: bool,
    /// Bit `index + 512` marks tick array `index` as holding liquidity.
    pub tick_array_bitmap: [u64; BITMAP_LIMBS],
}

impl MeteoraDlmmProPool {
    /// Decodes a `Pool` account's data. The caller checks that the account is
    /// owned by [`METEORA_DLMM_PRO`].
    pub fn decode(data: &[u8]) -> Result<Self, BuildError> {
        if data.len() < POOL_MIN_SIZE || read::<8>(data, 0)? != POOL_DISCRIMINATOR {
            return Err(BuildError::InvalidPoolData { market: MARKET });
        }
        let mut tick_array_bitmap = [0u64; BITMAP_LIMBS];
        for (limb, offset) in tick_array_bitmap.iter_mut().zip((OFF_TICK_ARRAY_BITMAP..).step_by(8)) {
            *limb = u64::from_le_bytes(read(data, offset)?);
        }
        Ok(Self {
            token_x_mint: Pubkey::new_from_array(read(data, OFF_TOKEN_X_MINT)?),
            token_y_mint: Pubkey::new_from_array(read(data, OFF_TOKEN_Y_MINT)?),
            reserve_x: Pubkey::new_from_array(read(data, OFF_RESERVE_X)?),
            reserve_y: Pubkey::new_from_array(read(data, OFF_RESERVE_Y)?),
            liquidity: u128::from_le_bytes(read(data, OFF_LIQUIDITY)?),
            sqrt_price: u128::from_le_bytes(read(data, OFF_SQRT_PRICE)?),
            tick_current: i32::from_le_bytes(read(data, OFF_TICK_CURRENT)?),
            tick_spacing: u16::from_le_bytes(read(data, OFF_TICK_SPACING)?),
            pool_status: u16::from_le_bytes(read(data, OFF_POOL_STATUS)?),
            base_fee_mode: read::<1>(data, OFF_BASE_FEE_MODE)?[0],
            collect_fee_mode: read::<1>(data, OFF_COLLECT_FEE_MODE)?[0],
            extensions: read::<1>(data, OFF_EXTENSIONS)?[0],
            bitmap_extension_initialized: read::<1>(data, OFF_BITMAP_EXTENSION_INITIALIZED)?[0] != 0,
            tick_array_bitmap,
        })
    }

    /// The reason Prism leaves this pool out, or `None` when the pool account
    /// shows none. Prism checks these in the same order. The last one,
    /// [`MeteoraDlmmProSkip::NoLiquidity`], is not a Prism skip: Prism reads
    /// such a pool and trades nothing on it, so its slot is wasted.
    ///
    /// Not visible here, and still left out by Prism: a Token-2022 mint with
    /// an active transfer fee or hook, `NonTransferable`, or a paused mint
    /// (read the mint accounts), and a base fee scheduler whose state fails at
    /// the current clock.
    pub fn skip_reason(&self) -> Option<MeteoraDlmmProSkip> {
        if self.pool_status & STATUS_SWAP_DISABLED != 0 {
            Some(MeteoraDlmmProSkip::SwapsDisabled)
        } else if self.extensions & !EXTENSION_LIQUIDITY_MINING != 0 {
            Some(MeteoraDlmmProSkip::UnsupportedExtension)
        } else if self.collect_fee_mode > MAX_COLLECT_FEE_MODE {
            Some(MeteoraDlmmProSkip::UnknownCollectFeeMode)
        } else if self.tick_spacing == 0 {
            Some(MeteoraDlmmProSkip::ZeroTickSpacing)
        } else if self.bitmap_extension_initialized && !bitmap_covers_ticks(self.tick_spacing) {
            Some(MeteoraDlmmProSkip::BitmapExtensionBelowSpacing7)
        } else if self.liquidity >> 64 != 0 {
            Some(MeteoraDlmmProSkip::LiquidityTooLarge)
        } else if self.base_fee_mode > MAX_BASE_FEE_MODE {
            Some(MeteoraDlmmProSkip::UnknownBaseFeeMode)
        } else if self.tick_array_bitmap.iter().all(|limb| *limb == 0) {
            Some(MeteoraDlmmProSkip::NoLiquidity)
        } else {
            None
        }
    }

    /// Index of the tick array that holds the current tick:
    /// `floor(floor(tick_current / tick_spacing) / 128)`. `None` at a tick
    /// spacing of zero.
    pub fn current_tick_array_index(&self) -> Option<i32> {
        tick_array_index_of(self.tick_current, self.tick_spacing)
    }

    /// The pool bitmap marks tick array `index` as holding liquidity.
    pub fn tick_array_marked(&self, index: i32) -> bool {
        tick_array_marked(&self.tick_array_bitmap, index)
    }

    /// The first tick array a swap reads in one direction: the nearest marked
    /// array from the current one, inclusive. `swap_for_y` sells token X
    /// (toward lower indexes). `None`: no liquidity that way.
    ///
    /// Prism trades a direction only when this array is among the slot's tick
    /// arrays.
    pub fn first_tick_array_index(&self, swap_for_y: bool) -> Option<i32> {
        next_tick_array_index(&self.tick_array_bitmap, swap_for_y, self.current_tick_array_index()?)
    }

    /// The tick arrays to submit, by index: up to three arrays the pool
    /// bitmap marks, `None` for an empty slot.
    ///
    /// Prism reads only marked arrays. It trades a direction when that
    /// direction's first marked array (at or past the current array) is among
    /// the slots, and its walk ends at the first marked array that is not. So
    /// the choice is:
    ///
    /// 1. the first marked array of each direction (one array when the
    ///    current array is marked), so both directions are live whenever the
    ///    pool has liquidity on both sides;
    /// 2. then the next marked arrays outward, alternating sides and starting
    ///    with the shallower one (the lower side on a tie); a side with no
    ///    marked array left gives its slot to the other side.
    ///
    /// An unmarked current array is never selected: Prism leaves it out of
    /// the swap, and the account may not exist.
    ///
    /// Order: the current array if selected, then the lower arrays from the
    /// nearest, then the upper arrays from the nearest.
    pub fn tick_array_indexes(&self) -> [Option<i32>; TICK_ARRAY_SLOTS] {
        let mut out = [None; TICK_ARRAY_SLOTS];
        let Some(start) = self.current_tick_array_index() else {
            return out;
        };
        let bitmap = &self.tick_array_bitmap;
        let below = |index: i32| index.checked_sub(1).and_then(|from| next_tick_array_index(bitmap, true, from));
        let above = |index: i32| index.checked_add(1).and_then(|from| next_tick_array_index(bitmap, false, from));
        // A marked current array is the first array of both directions.
        let current = Some(start).filter(|index| tick_array_marked(bitmap, *index));
        let (mut next_lower, mut next_upper) = match current {
            Some(index) => (below(index), above(index)),
            None => (
                next_tick_array_index(bitmap, true, start),
                next_tick_array_index(bitmap, false, start),
            ),
        };
        // Each side's marked arrays past the current one, nearest first.
        let mut lower = [None; TICK_ARRAY_SLOTS];
        let mut upper = [None; TICK_ARRAY_SLOTS];
        let (mut lower_len, mut upper_len) = (0usize, 0usize);
        for _ in usize::from(current.is_some())..TICK_ARRAY_SLOTS {
            let take_lower = match (next_lower, next_upper) {
                (None, None) => break,
                (Some(_), None) => true,
                (None, Some(_)) => false,
                (Some(_), Some(_)) => lower_len <= upper_len,
            };
            if take_lower {
                if let Some(slot) = lower.get_mut(lower_len) {
                    *slot = next_lower;
                }
                lower_len = lower_len.saturating_add(1);
                next_lower = next_lower.and_then(below);
            } else {
                if let Some(slot) = upper.get_mut(upper_len) {
                    *slot = next_upper;
                }
                upper_len = upper_len.saturating_add(1);
                next_upper = next_upper.and_then(above);
            }
        }
        let selected = current.into_iter().chain(lower.into_iter().flatten()).chain(upper.into_iter().flatten());
        for (slot, index) in out.iter_mut().zip(selected) {
            *slot = Some(index);
        }
        out
    }

    /// Builds the slot's accounts for the pool at address `pool`: reserves
    /// and mints from the pool account, the oracle PDA, the bitmap extension
    /// PDA when the pool has one, and the tick arrays of
    /// [`Self::tick_array_indexes`].
    ///
    /// Returns [`BuildError::UnsupportedPoolState`] for a pool Prism leaves
    /// out or cannot trade ([`Self::skip_reason`]), so the caller does not
    /// spend 14 accounts on a dead slot.
    pub fn accounts(&self, pool: Pubkey) -> Result<MeteoraDlmmProAccounts, BuildError> {
        if let Some(reason) = self.skip_reason() {
            return Err(BuildError::UnsupportedPoolState {
                market: MARKET,
                reason: reason.as_str(),
            });
        }
        let tick_array_bitmap_extension = if self.bitmap_extension_initialized {
            Some(tick_array_bitmap_extension_address(pool)?)
        } else {
            None
        };
        let mut tick_arrays = [None; TICK_ARRAY_SLOTS];
        for (slot, index) in tick_arrays.iter_mut().zip(self.tick_array_indexes()) {
            if let Some(index) = index {
                *slot = Some(tick_array_address(pool, index)?);
            }
        }
        Ok(MeteoraDlmmProAccounts {
            pool,
            reserve_x: self.reserve_x,
            reserve_y: self.reserve_y,
            token_x_mint: self.token_x_mint,
            token_y_mint: self.token_y_mint,
            oracle: oracle_address(pool)?,
            tick_array_bitmap_extension,
            tick_arrays,
        })
    }
}

/// Index of the tick array that holds `tick_id`. `None` at a tick spacing of
/// zero.
pub fn tick_array_index_of(tick_id: i32, tick_spacing: u16) -> Option<i32> {
    tick_id
        .checked_div_euclid(i32::from(tick_spacing))?
        .checked_div_euclid(TICKS_PER_ARRAY)
}

/// `bitmap` marks tick array `index`. An index outside -512..=511 is never
/// marked.
pub fn tick_array_marked(bitmap: &[u64; BITMAP_LIMBS], index: i32) -> bool {
    bitmap_bit(index).is_some_and(|bit| {
        bitmap
            .get(bit / 64)
            .is_some_and(|limb| (limb >> (bit % 64)) & 1 == 1)
    })
}

/// The nearest marked tick array from `from`, inclusive, in the swap's
/// direction (`swap_for_y` moves toward lower indexes). A `from` outside the
/// bitmap resumes at its edge when the swap moves toward the bitmap. `None`:
/// no liquidity left that way.
pub fn next_tick_array_index(bitmap: &[u64; BITMAP_LIMBS], swap_for_y: bool, from: i32) -> Option<i32> {
    let (min, max) = (-BITMAP_HALF, BITMAP_HALF - 1);
    let from = if from > max {
        if !swap_for_y {
            return None;
        }
        max
    } else if from < min {
        if swap_for_y {
            return None;
        }
        min
    } else {
        from
    };
    let bit = bitmap_bit(from)?;
    let (limb_at, bit_at) = (bit / 64, u32::try_from(bit % 64).ok()?);
    let index = |limb: usize, bit: u32| -> Option<i32> {
        let offset = limb.checked_mul(64)?.checked_add(usize::try_from(bit).ok()?)?;
        i32::try_from(offset).ok()?.checked_sub(BITMAP_HALF)
    };
    let highest = |value: u64| 63u32.saturating_sub(value.leading_zeros());
    if swap_for_y {
        // The highest set bit at or under `bit`.
        let masked = bitmap.get(limb_at)? & (u64::MAX >> 63u32.saturating_sub(bit_at));
        if masked != 0 {
            return index(limb_at, highest(masked));
        }
        (0..limb_at)
            .rev()
            .find_map(|limb| bitmap.get(limb).filter(|value| **value != 0).map(|value| (limb, highest(*value))))
            .and_then(|(limb, bit)| index(limb, bit))
    } else {
        // The lowest set bit at or over `bit`.
        let masked = bitmap.get(limb_at)? & u64::MAX.checked_shl(bit_at)?;
        if masked != 0 {
            return index(limb_at, masked.trailing_zeros());
        }
        (limb_at.saturating_add(1)..BITMAP_LIMBS)
            .find_map(|limb| {
                bitmap
                    .get(limb)
                    .filter(|value| **value != 0)
                    .map(|value| (limb, value.trailing_zeros()))
            })
            .and_then(|(limb, bit)| index(limb, bit))
    }
}

/// The oracle PDA of a pool: `["oracle", pool]`.
pub fn oracle_address(pool: Pubkey) -> Result<Pubkey, BuildError> {
    pda(&[b"oracle", pool.as_ref()])
}

/// The tick-array bitmap extension PDA of a pool: `["bitmap", pool]`. The
/// account exists only for a pool whose `bitmap_extension_initialized` is set.
pub fn tick_array_bitmap_extension_address(pool: Pubkey) -> Result<Pubkey, BuildError> {
    pda(&[b"bitmap", pool.as_ref()])
}

/// A tick array PDA of a pool: `["tick_array", pool, index as i32 LE]`.
pub fn tick_array_address(pool: Pubkey, index: i32) -> Result<Pubkey, BuildError> {
    pda(&[b"tick_array", pool.as_ref(), &index.to_le_bytes()])
}

/// A reserve PDA of a pool: `["reserve", mint, pool]`. The pool account also
/// stores both reserves.
pub fn reserve_address(mint: Pubkey, pool: Pubkey) -> Result<Pubkey, BuildError> {
    pda(&[b"reserve", mint.as_ref(), pool.as_ref()])
}

fn pda(seeds: &[&[u8]]) -> Result<Pubkey, BuildError> {
    Pubkey::try_find_program_address(seeds, &METEORA_DLMM_PRO)
        .map(|(address, _)| address)
        .ok_or(BuildError::AddressDerivationFailed { market: MARKET })
}

/// The whole tick range at `tick_spacing` maps to arrays inside the pool's
/// own bitmap: a spacing of 7 or more.
fn bitmap_covers_ticks(tick_spacing: u16) -> bool {
    let (Some(lowest), Some(highest)) = (
        tick_array_index_of(-MAX_TICK_ID, tick_spacing),
        tick_array_index_of(MAX_TICK_ID, tick_spacing),
    ) else {
        return false;
    };
    lowest >= -BITMAP_HALF && highest < BITMAP_HALF
}

fn bitmap_bit(index: i32) -> Option<usize> {
    index
        .checked_add(BITMAP_HALF)
        .and_then(|bit| usize::try_from(bit).ok())
        .filter(|bit| *bit < BITMAP_LIMBS * 64)
}

fn read<const N: usize>(data: &[u8], offset: usize) -> Result<[u8; N], BuildError> {
    offset
        .checked_add(N)
        .and_then(|end| data.get(offset..end))
        .and_then(|bytes| <[u8; N]>::try_from(bytes).ok())
        .ok_or(BuildError::InvalidPoolData { market: MARKET })
}

/// A real account is writable; the program-id placeholder is read-only, since
/// a writable program id would write-lock the DLMM Pro program.
fn push_w_or_program(out: &mut Vec<AccountMeta>, key: Option<Pubkey>) {
    match key {
        Some(key) if key != METEORA_DLMM_PRO => push_w(out, key),
        _ => push_ro(out, METEORA_DLMM_PRO),
    }
}

pub(super) fn append(out: &mut Vec<AccountMeta>, accounts: MeteoraDlmmProAccounts) {
    push_w(out, accounts.pool);
    push_w(out, accounts.reserve_x);
    push_w(out, accounts.reserve_y);
    push_ro(out, accounts.token_x_mint);
    push_ro(out, accounts.token_y_mint);
    push_w(out, accounts.oracle);
    push_w_or_program(out, accounts.tick_array_bitmap_extension);
    push_ro(out, METEORA_DLMM_PRO_POOL_AUTHORITY);
    push_ro(out, METEORA_DLMM_PRO_EVENT_AUTHORITY);
    push_ro(out, SPL_MEMO);
    push_ro(out, METEORA_DLMM_PRO);
    for tick_array in accounts.tick_arrays {
        push_w_or_program(out, tick_array);
    }
}
