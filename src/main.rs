fn mod_pow(mut base: u64,mut exp: u64, modulus:u64)-> u64 {
    if modulus == 1{
        return 0;
    }
    let mut result = 1;
    base %= modulus;
    while exp > 0 {
        if exp % 2 == 1 {
            result = ((result as u128 * base as u128) % modulus as u128) as u64;
        }
        exp >>= 1 ;
        base = ((base as u128 * base as u128)% modulus as u128)as u64;
    }
    result
}
struct Proof {
    t:u64,
    c:u64,
    s:u64,
}
fn main() {
    let p: u64 = 23;
    let q: u64 = 22;
    let g: u64 = 5;

    let secret_x: u64 = 6;
    let public_y = mod_pow(g,secret_x,p);

    println!("=== Public Parameters === ");
    println!("p={},g={},public_y(g^x mod p) = {}\n",p,g,public_y);

    let r : u64 = 13;
    let t = mod_pow(g,r,p);

    let c:u64 = 7;

    let s = (r+(c*secret_x)%q)%q;

    let proof = Proof {t,c,s};
    println!("=== Proof Generated (secret_x is Not shared!)===");
    println!("t={},c = {},s={}\n",proof.t,proof.c,proof.s);

    let lhs = mod_pow(g,proof.s,p);
    let rhs = (proof.t * mod_pow(public_y,proof.c,p))%p;

    println!("=== Verification ===");
    println!("LHS (g^s mod p) = {}",lhs);
    println!("RHS (t * y^c mod p)= {}",rhs);

    if lhs == rhs {
        println!("Result : VALID PROOF! Prover knows secret x without revealing it.");   
    }else {
        println!("Result: INVALID PROOF!");
    }
}
