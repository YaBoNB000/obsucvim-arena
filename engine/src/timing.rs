//! Timing-guard policy shared by the CLI and the v15 template generator.
//!
//! The timing guard samples `os.clock()` every 128 dispatch steps. Because a
//! single GC pause or scheduler stall can look like a 100x relative spike,
//! the production default is intentionally `soft`: sustained anomalies are
//! diagnosed with a deterministic fail-closed error after several consecutive
//! samples instead of silently poisoning the bytecode lane (which could
//! surface as an unpredictable nil call in business code).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimingMode {
	/// Disable timing sampling decisions (other guards stay enabled).
	Off,
	/// Sample and record anomaly markers only in audit-enabled builds; never
	/// modifies execution behavior.
	Warn,
	/// Default: require consecutive slow windows before raising a deterministic
	/// error; never poisons bytecode keys or lanes.
	Soft,
	/// Legacy high-sensitivity policy: two consecutive slow windows perturb the
	/// frame lane. Intended only for explicitly requested offline analysis.
	Strict,
}

impl Default for TimingMode {
	fn default() -> Self {
		Self::Soft
	}
}

impl TimingMode {
	pub const VALUES: &'static str = "off|warn|soft|strict";

	pub fn parse(raw: &str) -> Option<Self> {
		match raw {
			"off" => Some(Self::Off),
			"warn" => Some(Self::Warn),
			"soft" => Some(Self::Soft),
			"strict" => Some(Self::Strict),
			_ => None,
		}
	}

	pub fn as_str(self) -> &'static str {
		match self {
			Self::Off => "off",
			Self::Warn => "warn",
			Self::Soft => "soft",
			Self::Strict => "strict",
		}
	}

	/// Resolve the effective mode from the guard switch and an explicit CLI
	/// choice. `--no-guard` conflicts with an explicit `strict` request and
	/// otherwise disables the timing guard when no mode was requested.
	pub fn resolve(guard: bool, explicit: Option<Self>) -> Result<Self, String> {
		if !guard {
			if explicit == Some(Self::Strict) {
				return Err(
					"--timing-mode strict conflicts with --no-guard".to_string(),
				);
			}
			return Ok(explicit.unwrap_or(Self::Off));
		}
		Ok(explicit.unwrap_or(Self::Soft))
	}
}

#[cfg(test)]
mod tests {
	use super::TimingMode;

	#[test]
	fn timing_mode_parse_and_format_roundtrip_all_variants() {
		for (raw, mode) in [
			("off", TimingMode::Off),
			("warn", TimingMode::Warn),
			("soft", TimingMode::Soft),
			("strict", TimingMode::Strict),
		] {
			assert_eq!(TimingMode::parse(raw), Some(mode));
			assert_eq!(mode.as_str(), raw);
		}
		for bad in ["", "OFF", "Soft", "loud", "0", "soft " ] {
			assert_eq!(TimingMode::parse(bad), None, "must reject {bad:?}");
		}
	}

	#[test]
	fn timing_mode_default_is_soft() {
		assert_eq!(TimingMode::default(), TimingMode::Soft);
		assert_eq!(TimingMode::resolve(true, None), Ok(TimingMode::Soft));
	}

	#[test]
	fn timing_mode_conflict_and_noguard_resolution() {
		assert_eq!(
			TimingMode::resolve(false, Some(TimingMode::Strict)),
			Err("--timing-mode strict conflicts with --no-guard".to_string())
		);
		assert_eq!(TimingMode::resolve(false, None), Ok(TimingMode::Off));
		assert_eq!(
			TimingMode::resolve(false, Some(TimingMode::Off)),
			Ok(TimingMode::Off)
		);
		assert_eq!(
			TimingMode::resolve(false, Some(TimingMode::Warn)),
			Ok(TimingMode::Warn)
		);
		assert_eq!(
			TimingMode::resolve(false, Some(TimingMode::Soft)),
			Ok(TimingMode::Soft)
		);
		for mode in [
			TimingMode::Off,
			TimingMode::Warn,
			TimingMode::Soft,
			TimingMode::Strict,
		] {
			assert_eq!(TimingMode::resolve(true, Some(mode)), Ok(mode));
		}
	}
}
