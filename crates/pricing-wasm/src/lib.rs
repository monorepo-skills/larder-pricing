//! The pricing engine compiled to WebAssembly for the web apps (`@larder/pricing-wasm`).

use pricing_core::Line;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct JsLine {
    product_id: String,
    unit_price_minor: i64,
    quantity: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct JsQuote {
    subtotal_minor: i64,
    discount_minor: i64,
    total_minor: i64,
    applied_codes: Vec<String>,
}

#[wasm_bindgen(js_name = quoteBasket)]
pub fn quote_basket(lines: JsValue, promo_codes: Vec<String>) -> Result<JsValue, JsError> {
    let lines: Vec<JsLine> = serde_wasm_bindgen::from_value(lines)?;
    let lines: Vec<Line> = lines
        .into_iter()
        .map(|l| Line {
            product_id: l.product_id,
            unit_price_minor: l.unit_price_minor,
            quantity: l.quantity,
            substitute_price_minor: None,
        })
        .collect();
    let q = pricing_core::quote(&lines, &promo_codes);
    Ok(serde_wasm_bindgen::to_value(&JsQuote {
        subtotal_minor: q.subtotal_minor,
        discount_minor: q.discount_minor,
        total_minor: q.total_minor,
        applied_codes: q.applied_codes,
    })?)
}
