//! A canister that uses the export macros and `export_candid!()` without depending on `candid`
//! directly. If a macro emits a bare `::candid::` path again, this crate stops compiling.

use ic_cdk::{init, post_upgrade, pre_upgrade, query, update};

fn decode(bytes: Vec<u8>) -> Vec<u8> {
    bytes
}

fn encode(result: Vec<u8>) -> Vec<u8> {
    result
}

#[init]
fn init(_seed: u64) {}

#[pre_upgrade]
fn pre_upgrade() {}

#[post_upgrade]
fn post_upgrade(_seed: u64) {}

#[query]
fn greet(name: String) -> (String, u32) {
    (name, 1)
}

#[query(composite = true)]
async fn composite() {}

#[update]
fn unit() {}

#[update(hidden = true)]
fn hidden() -> u32 {
    0
}

#[query(decode_with = "decode", encode_with = "encode")]
fn raw(bytes: Vec<u8>) -> Vec<u8> {
    bytes
}

ic_cdk::export_candid!();

#[cfg(test)]
mod tests {
    #[test]
    fn candid_interface() {
        let expected = "\
service : (nat64) -> {
  composite : () -> () composite_query;
  greet : (text) -> (text, nat32) query;
  raw : (blob) -> (blob) query;
  unit : () -> ();
}";
        assert_eq!(super::__export_service().trim(), expected);
    }
}
