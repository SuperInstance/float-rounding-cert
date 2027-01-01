//! Print the certificate for the pinned E4 reduction and verify it.
//!
//! ```text
//! cargo run --example summary
//! ```

use float_rounding_cert::{issue, verify};

fn main() {
    let certificate = issue().expect("the pinned record issues");
    let report = verify(&certificate);
    print!("{}", report.summary());
    for count in float_rounding_cert::counts() {
        println!("{} {}", count.id, count.as_ratio());
    }
    println!("verdict: {}", report.verdict().code());
    if !report.accepted() {
        println!("refused: {}", report.detail());
    }
}
