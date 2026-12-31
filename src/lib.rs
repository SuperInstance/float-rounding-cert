//! # float-rounding-cert
//!
//! A bounded certificate for one float reduction.
//!
//! The certificate names a **spec** — format, rounding attribute, FMA
//! contract, reduction schedule, accumulator, exceptional-value policy,
//! reference relation — and then splits the claim the way the
//! exact-substrate thesis splits every other organ:
//!
//! - **determined by construction:** the spec fields, the pinned-schedule
//!   bits, and the exact dyadic expansion of the stored words;
//! - **residual bounded:** the rounding bound, an outward enclosure in a
//!   named scaled integer domain, and the measured fraction of summation
//!   orders that change bits, printed with its denominator.
//!
//! The discriminating control is the E4 float reduction: the same
//! 1,048,576 binary32 elements summed in two documented orders. A
//! certifier that PASSes that pair as bitwise is refused. The control
//! must discriminate.
//!
//! `issue` builds the certificate from the seeds. `verify` re-derives
//! every verdict from those seeds and from the observations; the stored
//! verdict is checked, never trusted.
//!
//! Honest default: **claim A** (validity / reproducibility-per-FLOP).
//! Understanding-per-compute is not claimed.
//!
//! ```rust
//! use float_rounding_cert::{issue, verify};
//!
//! let certificate = issue().expect("the pinned record issues");
//! let report = verify(&certificate);
//! assert!(report.accepted());
//! assert!(report.control_discriminates());
//! ```
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod bits;
pub mod certificate;
pub mod e4;
pub mod residual;
pub mod spec;
pub mod verdict;

pub use certificate::{issue, parse, seal, verify};
pub use e4::{campaign, Campaign, ORDERINGS_TESTED};
pub use spec::Spec;
pub use verdict::Report;
pub use verdict::{ClaimClass, Derivation, Rate};

/// The frozen pre-registration digest of [`PREREG.md`](../PREREG.md),
/// recorded before any of O2–O20 was evaluated.
pub const PREREG_SHA256: &str = "55881abcb1916cdf4866f622dc91e46a8475ca07dd8d65da92d646efffdf0ed3";

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;
