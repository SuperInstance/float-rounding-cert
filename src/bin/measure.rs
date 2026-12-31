//! Print the re-derived E4 campaign: control bits and the order-sensitivity
//! fraction with its denominator.

use float_rounding_cert::{campaign, issue, verify};

fn main() {
    let campaign = campaign();
    println!("input_digest={:016x}", campaign.input_digest);
    println!("O0_bits={:08x}", campaign.reference_bits());
    println!("O1_bits={:08x}", campaign.chunked_bits());
    println!("control_discriminates={}", campaign.control_discriminates);
    println!(
        "orderings_differing_from_reference / orderings_tested = {}",
        campaign.differing.as_ratio()
    );
    println!(
        "distinct_bit_patterns / orderings_tested = {}",
        campaign.distinct.as_ratio()
    );
    for obs in &campaign.orderings {
        println!(
            "{} {} bits={:08x} float32_ulp_from_O0={}",
            obs.id, obs.schedule, obs.bits, obs.ulp_from_reference
        );
    }
    match issue() {
        Ok(certificate) => {
            let report = verify(&certificate);
            println!("verify_accepted={}", report.accepted());
            print!("{}", report.summary());
            if !report.accepted() {
                eprintln!("verify refused: {}", report.detail());
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("issue failed: {e}");
            std::process::exit(1);
        }
    }
}
