//! Claim classes, the re-derived verdict, and the two-number rate.

use honest_core::Verdict;

/// The claim class a path earns from its evidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ClaimClass {
    /// Spec pins the schedule; observations match bit for bit.
    Bitwise,
    /// Spec names a float32-ulp bound; observations sit inside it.
    Ulp,
    /// Residual enclosure contains every observed result, and is not vacuous.
    BoundedAgreement,
    /// The stronger claim failed. FAIL is a certifiable result.
    Fail,
}

impl ClaimClass {
    /// Wire name.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Bitwise => "bitwise",
            Self::Ulp => "ulp",
            Self::BoundedAgreement => "bounded-agreement",
            Self::Fail => "FAIL",
        }
    }
}

impl core::fmt::Display for ClaimClass {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A count paired with the count it is a count of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rate {
    numerator: u64,
    denominator: u64,
}

impl Rate {
    /// `numerator` out of `denominator`.
    pub const fn new(numerator: u64, denominator: u64) -> Self {
        Self {
            numerator,
            denominator,
        }
    }

    /// Counted part.
    pub const fn numerator(self) -> u64 {
        self.numerator
    }

    /// Population.
    pub const fn denominator(self) -> u64 {
        self.denominator
    }

    /// `numerator/denominator`.
    pub fn as_ratio(self) -> String {
        format!("{}/{}", self.numerator, self.denominator)
    }
}

impl core::fmt::Display for Rate {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} of {}", self.numerator, self.denominator)
    }
}

/// Residual enclosure in a named scaled integer domain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Enclosure {
    /// Lower endpoint, scale units.
    pub low: i128,
    /// Upper endpoint, scale units.
    pub high: i128,
    /// Scale: one unit is `2^{-scale_bits}` of 1.0.
    pub scale_bits: u32,
}

/// What the verifier re-derived.
#[derive(Clone, Debug)]
pub struct Derivation {
    /// Device the recorded E4 bits were measured on.
    pub device: String,
    /// Pinned-schedule class.
    pub pinned_class: ClaimClass,
    /// Unpinned bitwise class: FAIL when the control discriminates.
    pub unpinned_bitwise_class: ClaimClass,
    /// Unpinned bounded class.
    pub unpinned_class: ClaimClass,
    /// True when O0 bits ≠ O1 bits.
    pub control_discriminates: bool,
    /// Orderings that change bits, over orderings tested.
    pub order_sensitivity: Rate,
    /// Distinct bit patterns, over orderings tested.
    pub distinct_patterns: Rate,
    /// Canonical O0 bits.
    pub pinned_bits: String,
    /// Canonical O1 bits.
    pub chunked_bits: String,
    /// Observation enclosure.
    pub enclosure: Enclosure,
    /// Higham sequential bound width in scale units.
    pub rounding_bound_width: i128,
    /// Work units spent on re-derivation: orderings evaluated / 21.
    pub work_units: Rate,
    /// Honest default.
    pub claim_a: String,
    /// Notes printed with the verdict.
    pub notes: Vec<String>,
}

/// Verification report.
#[derive(Clone, Debug)]
pub struct Report {
    pub(crate) verdict: Verdict,
    pub(crate) derivation: Option<Derivation>,
    pub(crate) detail: String,
}

impl Report {
    /// Closed-vocabulary verdict.
    pub fn verdict(&self) -> Verdict {
        self.verdict
    }

    /// Whether the certificate verified.
    pub fn accepted(&self) -> bool {
        self.verdict.accepted()
    }

    /// Why, in either direction.
    pub fn detail(&self) -> &str {
        &self.detail
    }

    /// Re-derived facts, when verification got that far.
    pub fn derivation(&self) -> Option<&Derivation> {
        self.derivation.as_ref()
    }

    /// Whether the E4 control discriminated.
    pub fn control_discriminates(&self) -> bool {
        self.derivation
            .as_ref()
            .map(|d| d.control_discriminates)
            .unwrap_or(false)
    }

    /// Order-sensitivity fraction, when derived.
    pub fn order_sensitivity(&self) -> Option<Rate> {
        self.derivation.as_ref().map(|d| d.order_sensitivity)
    }

    /// Summary with every rate beside its denominator.
    pub fn summary(&self) -> String {
        match &self.derivation {
            Some(d) => summarise(d),
            None => format!("refused: {}", self.detail),
        }
    }
}

fn summarise(d: &Derivation) -> String {
    let mut out = String::new();
    out.push_str(&format!("device: {}\n", d.device));
    out.push_str(&format!(
        "determined: pinned schedule bits {}; class {}\n",
        d.pinned_bits, d.pinned_class
    ));
    out.push_str(&format!(
        "control: O0 {} vs O1 {}; discriminates: {}; unpinned bitwise {}\n",
        d.pinned_bits, d.chunked_bits, d.control_discriminates, d.unpinned_bitwise_class
    ));
    out.push_str(&format!(
        "residual: orderings_differing_from_reference / orderings_tested = {}; distinct_bit_patterns / orderings_tested = {}\n",
        d.order_sensitivity.as_ratio(),
        d.distinct_patterns.as_ratio()
    ));
    out.push_str(&format!(
        "enclosure: [{}, {}] scale 2^-{}; rounding_bound_width {} scale units\n",
        d.enclosure.low, d.enclosure.high, d.enclosure.scale_bits, d.rounding_bound_width
    ));
    out.push_str(&format!(
        "claim A work units: orderings re-derived {}\n",
        d.work_units.as_ratio()
    ));
    let r2 = crate::r2::fixture();
    out.push_str(&crate::r2::summary_line(&r2));
    out.push('\n');
    if let Ok(tf) = crate::testfloat::compare() {
        out.push_str(&format!(
            "testfloat_result_bits_agree / cases_checked = {}; testfloat_flag_agree / cases_checked = {}\n",
            tf.bits_agree.as_ratio(),
            tf.flags_agree.as_ratio()
        ));
    }
    out.push_str(&format!("gpu E4 replay: {}\n", crate::GPU_REPLAY));
    out.push_str(&format!("honest default: {}\n", d.claim_a));
    for note in &d.notes {
        out.push_str(&format!("note: {note}\n"));
    }
    out
}
