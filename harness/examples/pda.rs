use {solana_address::Address, std::str::FromStr};
fn main() {
    let p = Address::from_str("msigmtwzgXJHj2ext4XJjCDmpbcMuufFb5cHuwg6Xdt").unwrap();
    let (base, bump) = Address::find_program_address(&[], &p);
    println!("find_program_address([], msig) = {base} bump {bump}");
    let (b2, _) = Address::find_program_address(&[&[]], &p);
    println!("find_program_address([[]], msig) = {b2}");
}
