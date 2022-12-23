mod parser;
mod reader;

use js_sys::Uint8Array;
use wasm_bindgen::prelude::*;

// include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

// When the `wee_alloc` feature is enabled, use `wee_alloc` as the global
// allocator.
#[cfg(feature = "wee_alloc")]
#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

#[allow(non_upper_case_globals, non_camel_case_types, non_snake_case)]
#[wasm_bindgen]
pub fn parse(arr: &Uint8Array) -> JsValue {
    let buffer = arr.to_vec();
    let mut psr = parser::Parser::new(buffer);
    psr.parse();

    return JsValue::from_serde(&psr).unwrap();
}

#[cfg(test)]
mod tests {

    use crate::parser::Parser;
    use std::fs;
    #[test]
    fn test1() {
        let file_contents =
            fs::read("./replayFiles/Replay.replay").unwrap();
        let mut psr = Parser::new(file_contents);
        psr.parse();
    }

    #[test]
    fn test2() {
        let file_contents =
            fs::read("./replayFiles/Replay2.replay").unwrap();
        let mut psr = Parser::new(file_contents);
        psr.parse();
    }
}
