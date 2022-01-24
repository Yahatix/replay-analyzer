#[macro_use]
extern crate lazy_static;

mod parser;
mod reader;

use js_sys::{Uint8Array};
use wasm_bindgen::prelude::*;


// When the `wee_alloc` feature is enabled, use `wee_alloc` as the global
// allocator.
#[cfg(feature = "wee_alloc")]
#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

#[wasm_bindgen]
pub fn parse(arr: &Uint8Array) -> JsValue {
    let buffer = arr.to_vec();
    let mut psr = parser::Parser::new(buffer);
    psr.parse();

    return JsValue::from_serde(&psr).unwrap()
}