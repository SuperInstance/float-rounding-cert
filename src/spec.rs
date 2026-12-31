//! The named spec a float kernel is certified against.
//!
//! A certificate that says "this kernel is IEEE" is refused. Each field
//! can fail independently.

/// How the reduction schedule is named.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SchedulePin {
    /// The schedule is pinned: one named tree, one bit pattern.
    Pinned,
    /// The schedule is left free: order-sensitivity is residual.
    Unpinned,
}

/// The named spec.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spec {
    /// binary32.
    pub format: String,
    /// nearest-even.
    pub rounding: String,
    /// separate mul and add; FMA off.
    pub fma: String,
    /// Whether the reduction schedule is pinned.
    pub schedule: SchedulePin,
    /// binary32 accumulator.
    pub accumulator: String,
    /// finite observations; signed zeros preserved in the bit pattern.
    pub exceptional_policy: String,
    /// bit identity, or a named float32-ulp bound.
    pub reference_relation: String,
}

impl Spec {
    /// Spec for the pinned E4 fixed-order reduction.
    pub fn pinned_e4() -> Self {
        Self {
            format: "binary32".into(),
            rounding: "nearest-even".into(),
            fma: "separate".into(),
            schedule: SchedulePin::Pinned,
            accumulator: "binary32".into(),
            exceptional_policy: "finite-bits-preserved".into(),
            reference_relation: "bit-identity".into(),
        }
    }

    /// Spec for the unpinned E4 reduction: same format, free schedule.
    pub fn unpinned_e4() -> Self {
        let mut spec = Self::pinned_e4();
        spec.schedule = SchedulePin::Unpinned;
        spec.reference_relation = "float32-ulp".into();
        spec
    }

    /// Every required field is present and non-empty.
    pub fn missing_field(&self) -> Option<&'static str> {
        if self.format.is_empty() {
            return Some("format");
        }
        if self.rounding.is_empty() {
            return Some("rounding");
        }
        if self.fma.is_empty() {
            return Some("fma");
        }
        if self.accumulator.is_empty() {
            return Some("accumulator");
        }
        if self.exceptional_policy.is_empty() {
            return Some("exceptional_policy");
        }
        if self.reference_relation.is_empty() {
            return Some("reference_relation");
        }
        None
    }

    /// Wire name of the schedule pin.
    pub fn schedule_name(&self) -> &'static str {
        match self.schedule {
            SchedulePin::Pinned => "pinned",
            SchedulePin::Unpinned => "unpinned",
        }
    }
}

/// Refuse wording that claims more than a named-spec measurement.
pub fn refuses_overclaim(text: &str) -> Option<&'static str> {
    let lower = text.to_ascii_lowercase();
    if lower.contains("full ieee 754-2019") || lower.contains("full ieee-754-2019") {
        return Some("full IEEE 754-2019 conformance is not established");
    }
    if lower.contains("compiler correctness") {
        return Some("compiler correctness is not established");
    }
    if lower.contains("hardware correctness") {
        return Some("hardware correctness is not established");
    }
    if lower.contains("understanding-per-flop") || lower.contains("understanding-per-compute") {
        return Some("claim B (understanding) is not the default");
    }
    None
}
