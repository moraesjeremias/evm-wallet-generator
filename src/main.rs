use alloy::signers::local::PrivateKeySigner;

fn main() {
    let pk = PrivateKeySigner::random();
    println!("Wallet Address: {:?}", pk.address());
    println!("Wallet Private Key: {:?}", pk.credential().as_nonzero_scalar().to_string());
}
