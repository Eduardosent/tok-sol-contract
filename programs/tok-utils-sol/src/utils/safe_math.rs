use crate::error::CustomError;
use anchor_lang::prelude::*;

/// Trait to provide safe mathematical operations and token unit conversions.
/// Prevents overflows and handles decimal calculations securely.
pub trait SafeMath {
    /// Converts a decimal amount to atomic units (lamports).
    /// Example: 100.00 USDC (6 decimals) -> 100,000,000
    fn to_lamports(self, decimals: u8) -> Result<Self>
    where
        Self: Sized;

    /// Converts atomic units to a whole number, truncating decimals.
    /// Warning: Precision loss occurs (truncation).
    fn from_lamports(self, decimals: u8) -> Result<Self>
    where
        Self: Sized;

    /// Calculates a percentage using Basis Points (BPS).
    /// 10,000 BPS = 100%.
    /// Example: 250 BPS = 2.5%.
    fn percent_mul(self, basis_points: u16) -> Result<Self>
    where
        Self: Sized;

    fn safe_add(self, other: Self) -> Result<Self>
    where
        Self: Sized;
    fn safe_sub(self, other: Self) -> Result<Self>
    where
        Self: Sized;
    fn safe_mul(self, other: Self) -> Result<Self>
    where
        Self: Sized;
    fn safe_div(self, other: Self) -> Result<Self>
    where
        Self: Sized;
}

// Macro to implement the SafeMath trait for multiple numeric types automatically.
// This adheres to the DRY (Don't Repeat Yourself) principle.
macro_rules! impl_safe_math {
    ($($t:ty),+) => {
        $(
            impl SafeMath for $t {

                fn to_lamports(self, decimals: u8) -> Result<Self> {
                    // Calculate multiplier: 10^decimals
                    let multiplier = (10 as $t).checked_pow(decimals as u32)
                        .ok_or(CustomError::InvalidCalculation)?;

                    self.checked_mul(multiplier)
                        .ok_or(CustomError::InvalidCalculation.into())
                }

                fn from_lamports(self, decimals: u8) -> Result<Self> {
                    // Calculate divisor: 10^decimals
                    let divisor = (10 as $t).checked_pow(decimals as u32)
                        .ok_or(CustomError::InvalidCalculation)?;

                    self.checked_div(divisor)
                        .ok_or(CustomError::InvalidCalculation.into())
                }

                fn percent_mul(self, basis_points: u16) -> Result<Self> {
                    let bps = basis_points as $t;
                    let total_bps = 10_000 as $t;

                    self.checked_mul(bps)
                        .and_then(|v| v.checked_div(total_bps))
                        .ok_or(CustomError::InvalidCalculation.into())
                }

                fn safe_add(self, other: Self) -> Result<Self> {
                    self.checked_add(other).ok_or(CustomError::InvalidCalculation.into())
                }

                fn safe_sub(self, other: Self) -> Result<Self> {
                    self.checked_sub(other).ok_or(CustomError::InvalidCalculation.into())
                }

                fn safe_mul(self, other: Self) -> Result<Self> {
                    self.checked_mul(other).ok_or(CustomError::InvalidCalculation.into())
                }

                fn safe_div(self, other: Self) -> Result<Self> {
                    self.checked_div(other).ok_or(CustomError::InvalidCalculation.into())
                }
            }
        )+
    };
}

// Apply the implementation to standard unsigned integer types.
impl_safe_math!(u16, u32, u64, u128, i64);
