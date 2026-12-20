//! CLI boundary tests for the Phase 7 `--timing-mode` policy.
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Fixture(PathBuf);

impl Fixture {
	fn new() -> Self {
		let dir = std::env::temp_dir().join(format!(
			"obsucvim-timing-cli-{}-{}",
			std::process::id(),
			NEXT.fetch_add(1, Ordering::Relaxed)
		));
		std::fs::create_dir_all(&dir).unwrap();
		std::fs::write(dir.join("input.lua"), "print(1, 2)\n").unwrap();
		Self(dir)
	}

	fn run(&self, args: &[&str], extra_env: &[(&str, &str)]) -> Output {
		let input = self.0.join("input.lua");
		let output = self.0.join("out.lua");
		let mut cmd = Command::new(env!("CARGO_BIN_EXE_obsucvim"));
		cmd.current_dir(&self.0)
			.arg(&input)
			.arg(&output)
			.args(args);
		for (k, v) in extra_env {
			cmd.env(k, v);
		}
		cmd.output().unwrap()
	}

	fn dump_tsrc(&self, args: &[&str], extra_env: &[(&str, &str)]) -> String {
		let tsrc = self.0.join("tsrc.lua");
		let mut env = extra_env.to_vec();
		env.push(("OBSUCVIM_VM_TSRC", "1"));
		env.push(("OBSUCVIM_VM_TSRC_PATH", tsrc.to_str().unwrap()));
		let out = self.run(args, &env);
		assert!(
			out.status.success(),
			"generation failed: {}",
			String::from_utf8_lossy(&out.stderr)
		);
		std::fs::read_to_string(&tsrc).expect("OBSUCVIM_VM_TSRC_PATH must be written in test builds")
	}
}

impl Drop for Fixture {
	fn drop(&mut self) {
		let _ = std::fs::remove_dir_all(&self.0);
	}
}

#[test]
fn cli_help_and_timing_mode_validation() {
	let fx = Fixture::new();
	let help = Command::new(env!("CARGO_BIN_EXE_obsucvim"))
		.arg("--help")
		.output()
		.unwrap();
	assert!(help.status.success());
	let text = String::from_utf8_lossy(&help.stdout);
	assert!(text.contains("--timing-mode"), "--help omits --timing-mode: {text}");
	assert!(text.contains("soft"), "--help omits soft default: {text}");

	let bad = fx.run(&["--timing-mode", "bogus"], &[]);
	assert!(!bad.status.success(), "invalid timing mode must fail closed");
	assert!(
		String::from_utf8_lossy(&bad.stderr).contains("invalid value for --timing-mode"),
		"stderr: {}",
		String::from_utf8_lossy(&bad.stderr)
	);

	let missing = fx.run(&["--timing-mode"], &[]);
	assert!(!missing.status.success(), "missing timing mode value must fail closed");

	let conflict = fx.run(&["--no-guard", "--timing-mode", "strict"], &[]);
	assert!(!conflict.status.success(), "--no-guard + strict must conflict");
	assert!(
		String::from_utf8_lossy(&conflict.stderr).contains("conflicts with --no-guard"),
		"stderr: {}",
		String::from_utf8_lossy(&conflict.stderr)
	);
}

#[test]
fn cli_default_timing_mode_is_soft() {
	let fx = Fixture::new();
	let tsrc = fx.dump_tsrc(&["--preset", "v15", "--dialect", "luau", "--seed", "42"], &[]);
	assert!(tsrc.contains(">= 3 then"), "default mode must be soft (3 consecutive windows)");
	assert!(!tsrc.contains(">= 2 then"), "default must not use strict two-window poison");
	let idx = tsrc.find(">= 3 then").unwrap();
	let tail = &tsrc[idx..idx + 160.min(tsrc.len() - idx)];
	assert!(tail.contains("PD()"), "soft action must use bounded abort: {tail}");
}

#[test]
fn cli_timing_mode_codegen_contracts() {
	let fx = Fixture::new();
	let base = ["--preset", "v15", "--dialect", "luau", "--seed", "42"];

	let off = fx.dump_tsrc(&[&base[..], &["--timing-mode", "off"]].concat(), &[]);
	assert!(!off.contains("0.25") && !off.contains("128 == 0"));
	assert!(!off.contains(">= 3 then"));

	let warn = fx.dump_tsrc(&[&base[..], &["--timing-mode", "warn"]].concat(), &[]);
	assert!(warn.contains("* 100 and ") && warn.contains("> 0.25 then "));
	assert!(!warn.contains(">= 2 then") && !warn.contains(">= 3 then"));

	let soft = fx.dump_tsrc(&[&base[..], &["--timing-mode", "soft"]].concat(), &[]);
	assert!(soft.contains(">= 3 then"));
	assert!(!soft.contains(">= 2 then"));

	let strict = fx.dump_tsrc(&[&base[..], &["--timing-mode", "strict"]].concat(), &[]);
	assert!(strict.contains(">= 2 then"));
	assert!(!strict.contains(">= 3 then"));
	let idx = strict.find(">= 2 then").unwrap();
	let tail = &strict[idx..idx + 220.min(strict.len() - idx)];
	assert!(tail.contains("+2+") && tail.contains("%268435456"));

	let noguard = fx.dump_tsrc(&["--preset", "v15", "--dialect", "luau", "--seed", "42", "--no-guard"], &[]);
	assert!(
		!noguard.contains("0.25") && !noguard.contains("128 == 0"),
		"--no-guard without explicit mode resolves timing mode to off"
	);
	let noguard_soft = fx.dump_tsrc(
		&["--preset", "v15", "--dialect", "luau", "--seed", "42", "--no-guard", "--timing-mode", "soft"],
		&[],
	);
	assert!(noguard_soft.contains(">= 3 then"));
}

#[test]
fn cli_warn_audit_hook_is_gated() {
	let fx = Fixture::new();
	let base = ["--preset", "v15", "--dialect", "luau", "--seed", "42", "--timing-mode", "warn"];
	let without = fx.dump_tsrc(&base, &[]);
	assert!(
		!without.contains("OBSUCVIM_TIMING_AUDIT["),
		"warn must not embed runtime audit hooks without the audit env gate"
	);
	let with = fx.dump_tsrc(&base, &[("OBSUCVIM_TIMING_AUDIT", "1")]);
	assert!(
		with.contains("OBSUCVIM_TIMING_AUDIT["),
		"warn must record anomaly markers when audit hooks are enabled"
	);
	assert!(!with.contains(">= 2 then") && !with.contains(">= 3 then"));

	let soft_with = fx.dump_tsrc(
		&["--preset", "v15", "--dialect", "luau", "--seed", "42", "--timing-mode", "soft"],
		&[("OBSUCVIM_TIMING_AUDIT", "1")],
	);
	assert!(soft_with.contains("OBSUCVIM_TIMING_AUDIT["));

	let off_with = fx.dump_tsrc(
		&["--preset", "v15", "--dialect", "luau", "--seed", "42", "--timing-mode", "off"],
		&[("OBSUCVIM_TIMING_AUDIT", "1")],
	);
	assert!(!off_with.contains("OBSUCVIM_TIMING_AUDIT["));
}
