//! Larder pricing engine. All amounts are minor units (cents).
//!
//! The same discount split exists in larder-api (C#) and larder-storefront (TypeScript).
//! They must agree to the cent.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    pub product_id: String,
    pub unit_price_minor: i64,
    pub quantity: i64,
    /// Price of the item picked instead, when the ordered one was out of stock.
    #[serde(default)]
    pub substitute_price_minor: Option<i64>,
}

impl Line {
    /// A substituted item is charged at the lower of the two prices.
    pub fn total(&self) -> i64 {
        let unit = match self.substitute_price_minor {
            Some(sub) => sub.min(self.unit_price_minor),
            None => self.unit_price_minor,
        };
        unit * self.quantity
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Quote {
    pub subtotal_minor: i64,
    pub discount_minor: i64,
    pub total_minor: i64,
    pub applied_codes: Vec<String>,
}

pub mod promotions;

/// Prices a basket and applies promo codes.
pub fn quote(lines: &[Line], promo_codes: &[String]) -> Quote {
    let subtotal: i64 = lines.iter().map(Line::total).sum();
    let (discount, applied) = promotions::stack(subtotal, promo_codes);
    Quote {
        subtotal_minor: subtotal,
        discount_minor: discount,
        total_minor: subtotal - discount,
        applied_codes: applied,
    }
}

/// Splits a basket-level discount across lines in proportion to their value.
pub fn split_discount(line_totals: &[i64], discount: i64) -> Vec<i64> {
    let total: i64 = line_totals.iter().sum();
    if total == 0 {
        return vec![0; line_totals.len()];
    }
    let mut shares: Vec<i64> = line_totals
        .iter()
        .map(|&x| round_half_even(discount * x, total))
        .collect();
    // Give any rounding remainder to the largest line so the shares add up.
    let remainder = discount - shares.iter().sum::<i64>();
    let largest = line_totals
        .iter()
        .enumerate()
        .max_by_key(|(_, &x)| x)
        .map(|(i, _)| i)
        .unwrap_or(0);
    shares[largest] += remainder;
    shares
}

/// Integer division of non-negative numbers, rounding ties to even.
fn round_half_even(num: i64, den: i64) -> i64 {
    let q = num / den;
    let r = num % den;
    match (2 * r).cmp(&den) {
        std::cmp::Ordering::Less => q,
        std::cmp::Ordering::Greater => q + 1,
        std::cmp::Ordering::Equal => q + (q % 2),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_half_to_even() {
        assert_eq!(round_half_even(5, 2), 2);
        assert_eq!(round_half_even(7, 2), 4);
    }

    #[test]
    fn split_always_adds_up() {
        let shares = split_discount(&[333, 333, 334], 100);
        assert_eq!(shares.iter().sum::<i64>(), 100);
    }

    #[test]
    fn substitutes_charge_the_lower_price() {
        let line = Line {
            product_id: "oat-milk-1l".into(),
            unit_price_minor: 219,
            quantity: 2,
            substitute_price_minor: Some(249),
        };
        assert_eq!(line.total(), 438);
    }
}
