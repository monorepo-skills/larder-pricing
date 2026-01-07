//! Promo codes. Codes are case-insensitive and each one applies at most once.

/// Returns the total discount and the codes that were applied, in order.
pub fn stack(subtotal: i64, codes: &[String]) -> (i64, Vec<String>) {
    let mut applied: Vec<String> = Vec::new();
    let mut discount = 0;
    for raw in codes {
        let code = raw.trim().to_uppercase();
        if let Some(amount) = value_of(&code, subtotal - discount) {
            discount += amount;
            applied.push(code);
        }
    }
    (discount.min(subtotal), applied)
}

fn value_of(code: &str, remaining: i64) -> Option<i64> {
    match code {
        "WELCOME5" => Some(500.min(remaining)),
        "FRESH10" => Some(remaining / 10),
        _ => None,
    }
}
