//! A canister that renames `ic-cdk`, so the default `::ic_cdk` paths don't resolve.
//! The export macros use `crate = "..."` and `export_candid!` takes an explicit candid path.

#[my_cdk::query(crate = "my_cdk")]
fn greet(name: String) -> String {
    name
}

#[my_cdk::update(crate = "my_cdk")]
fn set(_value: candid::Nat) {}

my_cdk::export_candid!(::candid);

#[cfg(test)]
mod tests {
    #[test]
    fn candid_interface() {
        let expected = "service : { greet : (text) -> (text) query; set : (nat) -> () }";
        assert_eq!(super::__export_service().trim(), expected);
    }
}
