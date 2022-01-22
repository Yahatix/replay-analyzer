mod utils;
mod parser;
mod reader;

use js_sys::{Uint8Array};
use wasm_bindgen::prelude::*;
use serde_json::json;


// When the `wee_alloc` feature is enabled, use `wee_alloc` as the global
// allocator.
#[cfg(feature = "wee_alloc")]
#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

#[wasm_bindgen]
extern {
    fn alert(s: &str);
}

#[wasm_bindgen]
pub fn greet(name: &str) {
    alert(&format!("Hello, {}!", name));
}

#[wasm_bindgen]
pub fn parse(arr: &Uint8Array) -> String {
    let buffer = arr.to_vec();
    let mut psr = parser::Parser::new(buffer);
    psr.parse();
    return json!({
        "meta": psr.meta,
        "header": psr.header,
        "matchStats": psr.matchStats,
        "teamMatchStats": psr.teamMatchStats,
        "eliminations": psr.eliminations
      }).to_string();
}