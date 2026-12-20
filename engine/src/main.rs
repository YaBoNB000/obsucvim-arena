mod anti;
mod audit_gate;
mod guard;
mod limits;
mod ast;
mod junk;
mod lexer;
mod mangle;
mod minify;
mod parser;
mod printer;
mod rng;
mod symtab;
mod timing;
mod vmgen;

use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

struct Options {
	input: String,
	output: Option<String>,
	seed: Option<u64>,
	env_check: bool,
	luau: bool,
	v15: bool,
	scatter: bool,
	super_insn: bool,
	guard: bool,
	canary: bool,
	proto_layout: bool,
	ccpd: bool,
	minify: bool,
	timing_mode: timing::TimingMode,
}

fn print_help() {
	print!(
		"obsucvim {} — Luau VM obfuscator
Usage: obsucvim [options] <input.lua> [output.lua]

Options:
  -o, --output <file>    output file (default: stdout)
  --seed <n>             PRNG seed (default: system entropy; use a fixed seed
                         for reproducible output)
  --dialect <luau|lua51> target dialect (default: luau)
  --preset <v15|vm>      codegen preset (default: v15)
  --vm                   alias for --preset vm
  --guard                enable the runtime guard (default)
  --no-guard             disable the runtime guard
  --ccpd                 enable CCPD encoding (default on v15+luau; rejected
                         when combined with --preset vm or --dialect lua51)
  --no-ccpd              disable CCPD encoding
  --super-insn           enable super-instruction fusion (default)
  --no-super-insn        disable super-instruction fusion
  --canary               enable runtime canaries (default)
  --no-canary            disable runtime canaries
  --proto-layout         enable prototype layout shuffling (default)
  --no-proto-layout      disable prototype layout shuffling
  --scatter              enable register scatter (default)
  --no-scatter           disable register scatter
  --minify               minify output (default)
  --no-minify            emit unminified output
  --env-check            开启纯 Luau 环境语义校验（默认开启）
  --no-env-check         关闭纯 Luau 环境语义校验
  --timing-mode <mode>   timing guard policy: off|warn|soft|strict
                         (default: soft; off disables sampling decisions,
                         warn only records via audit-hooks, soft requires
                         consecutive slow windows and fails predictably,
                         strict keeps the legacy two-window lane poison)
  -h, --help             show this help
  --version              show version

Legacy flags removed in v0.2.0 fail closed with an explicit error:
  --preset low|medium|high|max, --bind-env, --no-body, --no-strings,
  --vm-seal-strings, --no-vm-seal-strings, --bind-key, --key-host
",
		VERSION
	);
}

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let mut opts = Options {
		input: String::new(),
		output: None,
		seed: None,
		env_check: true,
		luau: true,
		v15: true,
		scatter: true,
		super_insn: true,
		guard: true,
		canary: true,
		proto_layout: true,
		ccpd: true,
		minify: true,
		timing_mode: timing::TimingMode::default(),
	};
	let mut preset = String::from("v15");
	let mut ccpd_explicit: Option<bool> = None;
	let mut timing_explicit: Option<timing::TimingMode> = None;
	let mut i = 0;
	let mut positional: Vec<String> = Vec::new();
	while i < args.len() {
		match args[i].as_str() {
			"-h" | "--help" => {
				print_help();
				return ExitCode::SUCCESS;
			}
			"--version" => {
				println!("obsucvim {}", VERSION);
				return ExitCode::SUCCESS;
			}
			"-o" | "--output" => {
				i += 1;
				if i >= args.len() {
					eprintln!("error: --output requires a file");
					return ExitCode::FAILURE;
				}
				opts.output = Some(args[i].clone());
			}
			"--seed" => {
				i += 1;
				if i >= args.len() {
					eprintln!("error: --seed requires a number");
					return ExitCode::FAILURE;
				}
				match args[i].parse() {
					Ok(v) => opts.seed = Some(v),
					Err(_) => {
						eprintln!("error: --seed must be a number");
						return ExitCode::FAILURE;
					}
				}
			}
			"--dialect" => {
				i += 1;
				if i >= args.len() {
					eprintln!("error: --dialect requires a value (luau or lua51)");
					return ExitCode::FAILURE;
				}
				match args[i].as_str() {
					"luau" => opts.luau = true,
					"lua51" => opts.luau = false,
					other => {
						eprintln!(
							"error: invalid value for --dialect '{}' (expected luau or lua51)",
							other
						);
						return ExitCode::FAILURE;
					}
				}
			}
			"--preset" => {
				i += 1;
				if i >= args.len() {
					eprintln!("error: --preset requires a value (v15 or vm)");
					return ExitCode::FAILURE;
				}
				match args[i].as_str() {
					"v15" | "vm" => preset = args[i].clone(),
					other @ ("low" | "medium" | "high" | "max") => {
						eprintln!(
							"error: preset '{}' was removed in v0.2.0; supported presets: v15, vm",
							other
						);
						return ExitCode::FAILURE;
					}
					other => {
						eprintln!(
							"error: unknown preset '{}' (supported: v15, vm)",
							other
						);
						return ExitCode::FAILURE;
					}
				}
			}
			"--vm" => preset = String::from("vm"),
			"--guard" => opts.guard = true,
			"--no-guard" => opts.guard = false,
			"--ccpd" => ccpd_explicit = Some(true),
			"--no-ccpd" => ccpd_explicit = Some(false),
			"--super-insn" => opts.super_insn = true,
			"--no-super-insn" => opts.super_insn = false,
			"--canary" => opts.canary = true,
			"--no-canary" => opts.canary = false,
			"--proto-layout" => opts.proto_layout = true,
			"--no-proto-layout" => opts.proto_layout = false,
			"--scatter" => opts.scatter = true,
			"--no-scatter" => opts.scatter = false,
			"--minify" => opts.minify = true,
			"--no-minify" => opts.minify = false,
			"--env-check" => opts.env_check = true,
			"--no-env-check" => opts.env_check = false,
			"--timing-mode" => {
				i += 1;
				if i >= args.len() {
					eprintln!(
						"error: --timing-mode requires a value ({})",
						timing::TimingMode::VALUES
					);
					return ExitCode::FAILURE;
				}
				match timing::TimingMode::parse(&args[i]) {
					Some(mode) => {
						opts.timing_mode = mode;
						timing_explicit = Some(mode);
					}
					None => {
						eprintln!(
							"error: invalid value for --timing-mode '{}' (expected {})",
							args[i],
							timing::TimingMode::VALUES
						);
						return ExitCode::FAILURE;
					}
				}
			}
			"--bind-env" | "--bind-key" | "--key-host" | "--no-body" | "--no-strings"
			| "--vm-seal-strings" | "--no-vm-seal-strings" | "--no-key-host"
			| "--bind-executor" | "--no-bind-executor" | "--no-executor-guard" => {
				eprintln!("error: option '{}' was removed in v0.2.0", args[i]);
				return ExitCode::FAILURE;
			}
			s if s.starts_with('-') => {
				eprintln!("error: unknown option '{}'", s);
				print_help();
				return ExitCode::FAILURE;
			}
			_ => positional.push(args[i].clone()),
		}
		i += 1;
	}
	if positional.is_empty() {
		eprintln!("error: missing input file");
		print_help();
		return ExitCode::FAILURE;
	}
	opts.input = positional[0].clone();
	if positional.len() > 2 {
		eprintln!("error: unexpected extra argument '{}'", positional[2]);
		return ExitCode::FAILURE;
	}
	if positional.len() > 1 {
		opts.output = Some(positional[1].clone());
	}

	// Resolve preset + orthogonal flags with fail-closed conflict checks.
	opts.v15 = match preset.as_str() {
		"v15" => true,
		"vm" => false,
		_ => unreachable!(),
	};
	if !opts.v15 {
		if ccpd_explicit == Some(true) {
			eprintln!("error: --ccpd is incompatible with --preset vm");
			return ExitCode::FAILURE;
		}
		opts.ccpd = false;
	} else {
		opts.ccpd = ccpd_explicit.unwrap_or(true);
	}
	if !opts.luau {
		if ccpd_explicit == Some(true) {
			eprintln!("error: --ccpd requires --dialect luau");
			return ExitCode::FAILURE;
		}
		opts.ccpd = false;
	}
	if opts.ccpd && !opts.v15 {
		eprintln!("error: --ccpd requires --preset v15");
		return ExitCode::FAILURE;
	}
	if opts.ccpd && !opts.luau {
		eprintln!("error: --ccpd requires --dialect luau");
		return ExitCode::FAILURE;
	}
	match timing::TimingMode::resolve(opts.guard, timing_explicit) {
		Ok(mode) => opts.timing_mode = mode,
		Err(msg) => {
			eprintln!("error: {}", msg);
			return ExitCode::FAILURE;
		}
	}

	let luau = opts.luau;
	let seed = opts.seed;
	let src = match std::fs::read_to_string(&opts.input) {
		Ok(s) => s,
		Err(e) => {
			eprintln!("error: cannot read {}: {}", opts.input, e);
			return ExitCode::FAILURE;
		}
	};

	let result = (|| -> Result<String, String> {
		let mut block = parser::parse(&src, luau).map_err(|e| e.to_string())?;
		let table = symtab::resolve(&mut block);
		let mut rng = match seed {
			None => rng::Rng::from_entropy()?,
			Some(sv) => rng::Rng::new(sv),
		};

		// 核心底层管线：默认全开安全特性，并保留底层真实存在的正交 CLI 开关
		let mut seal_rng = rng.fork(0x5230_3632_5354_5253);
		vmgen::strseal::seal_literals(&mut block, &mut seal_rng);

		let vm_raw = audit_gate::audit_enabled("OBSUCVIM_VM_RAW");
		// Canaries fail-closed through the guard's abort path, so they only
		// exist in guard-enabled builds (their locals are emitted only there).
		let canary = opts.canary && opts.guard;
		// The environment probe is a fail-closed hardening layer: in a
		// guard-disabled build it would only penalize intentionally mocked
		// globals, so it follows the guard switch.
		let env_check = opts.env_check && opts.guard;
		// The compiler's record-layout switch is keyed to the v15 runtime;
		// the legacy `vm` preset expects the un-scattered layout.  Super
		// instructions (fused records / FV sections) are likewise a v15-only
		// feature; the legacy runtime rejects them.
		let scatter = opts.scatter && opts.v15;
		let super_insn = opts.super_insn && opts.v15;
		let program = vmgen::compile(
			&block,
			&table,
			&mut rng,
			!opts.luau,
			scatter,
			super_insn,
			canary,
			opts.proto_layout,
			opts.ccpd,
		);
		let caps = vmgen::caps::CapabilityManifest::from_program(
			&program,
			opts.guard,
			env_check,
		);
		let n = program.fns.len();
		let carrier_bytes: Vec<Vec<u8>> = program
			.fns
			.iter()
			.map(|b| program.carrier.encode(b))
			.collect();
		let carrier_lengths: Vec<usize> = carrier_bytes.iter().map(Vec::len).collect();
		let tsrc = vmgen::template::generate(vmgen::template::TemplateConfig {
			map: &program.opmap,
			slot_perm: &program.slot_perm,
			slot_perms: &program.slot_perms,
			lane_dialect: (program.lane_base, program.lane_step),
			carrier: &program.carrier,
			carrier_lengths: &carrier_lengths,
			luau_target: opts.luau,
			rng: &mut rng,
			n_fns: n,
			v15: opts.v15,
			include_loadstr: program.has_loadstr,
			nop_sites: &program.nop_sites,
			operand_sums: &program.operand_sums,
			operand_sums2: &program.operand_sums2,
			chaff: vmgen::template::ChaffConfig {
				folds: &program.chaff_folds,
				formula: (
					program.chaff_mul,
					program.chaff_coeffs,
					program.chaff_pos,
					program.chaff_fn,
				),
			},
			ck: (program.ck_km, program.ck_kc),
			mk: (program.mk1, program.mk2),
			blob: vmgen::template::BlobCipherConfig {
				km: program.blob_km,
				kc: program.blob_kc,
				seed: program.blob_seed,
				step: program.blob_step,
			},
			tags: &program.proto_layouts.iter().map(|l| l.as_tags()).collect::<Vec<_>>(),
			consts_safe: program.consts_mask_safe,
			block_starts: &program.block_starts,
			s_indices: &program.s_indices,
			super_insn,
			fv_sets: &program.fv_sets,
			fvck: (program.fv_m1, program.fv_mc),
			env_check,
			guard: opts.guard,
			canary,
			caps: &caps,
			ccpd: opts.ccpd,
			um_binding: (program.um_init, program.um_mul, program.um_expected),
			timing_mode: opts.timing_mode,
		});
		if audit_gate::audit_enabled("OBSUCVIM_VM_TSRC") {
			let path = audit_gate::audit_var("OBSUCVIM_VM_TSRC_PATH")
				.unwrap_or_else(|| "/tmp/vm_tsrc.lua".to_string());
			if let Err(e) = std::fs::write(&path, &tsrc) {
				eprintln!("[vm-tsrc] write {path} failed: {e}");
			}
		}

		if !opts.v15 {
			// Legacy `vm` runtime: the template emits `local VM = function(F1..Fn) ... end`;
			// feed each carrier-encoded function payload in order and call it.
			let call_args: Vec<String> = carrier_bytes
				.iter()
				.map(|b| format!("\"{}\"", printer::print_string_bytes(b, false)))
				.collect();
			let legacy_src = format!(
				"{}\nreturn VM({})",
				tsrc.trim_end_matches('\n'),
				call_args.join(", ")
			);
			let mut tblock = parser::parse(&legacy_src, opts.luau).map_err(|e| e.to_string())?;
			let mut ttable = symtab::resolve(&mut tblock);
			mangle::mangle(&mut ttable, &mut rng);
			let interp_src = printer::print_chunk_luau(&ttable, &tblock);
			if vm_raw {
				return Ok(interp_src);
			}
			if !opts.minify {
				return Ok(format!("\n{};", interp_src.trim_end_matches('\n')));
			}
			let m = minify::minify(&interp_src, opts.luau).map_err(|e| format!("minify: {}", e))?;
			return Ok(format!("\n{};", m.trim_end_matches('\n')));
		}

		let mut tblock = parser::parse(&tsrc, luau).map_err(|e| e.to_string())?;
		let mut ttable = symtab::resolve(&mut tblock);
		junk::inject(&mut tblock, &mut ttable, &mut rng, 2);
		mangle::mangle_v15_compact(&tblock, &mut ttable, &mut rng)
			.map_err(|e| format!("compact-name allocation: {e}"))?;

		let mut vm_name = String::from("VM");
		for st in tblock.stmts.iter() {
			if let ast::Stmt::Local { names, syms, .. } = st {
				if names.first().map(|s| s.as_str()) == Some("VM") {
					if let Some(id) = syms.first() {
						vm_name = ttable.syms[*id as usize].name.clone();
					}
				}
			}
		}

		let interp_src = printer::print_chunk_luau(&ttable, &tblock);
		let total_bytes: usize = carrier_bytes.iter().map(|c| c.len()).sum();
		let est_words = total_bytes / 4 + carrier_bytes.len() * vmgen::v15::CHUNKS + 4;
		let n_bw_slots = est_words / vmgen::v15::BW_SLOT_WORDS + 1;
		let mut slot_pool: Vec<i64> =
			(1..=std::cmp::max(126, n_bw_slots as i64 + 96)).collect();
		rng.shuffle(&mut slot_pool);
		let r1 = slot_pool[0];
		let r2 = slot_pool[1];
		let ks = slot_pool[2];
		let kg = slot_pool[3];
		let bw_slots: Vec<i64> = slot_pool[4..4 + n_bw_slots].to_vec();
		let sb_slot = slot_pool[4 + n_bw_slots];
		let sc_slot = slot_pool[5 + n_bw_slots];
		let kfrag: Vec<i64> = slot_pool[6 + n_bw_slots..11 + n_bw_slots].to_vec();
		let st_slots: Vec<i64> = slot_pool[11 + n_bw_slots..13 + n_bw_slots].to_vec();
		let cap_slots: [i64; 6] = [
			slot_pool[13 + n_bw_slots],
			slot_pool[14 + n_bw_slots],
			slot_pool[15 + n_bw_slots],
			slot_pool[16 + n_bw_slots],
			slot_pool[17 + n_bw_slots],
			slot_pool[18 + n_bw_slots],
		];
		let max_len = carrier_bytes.iter().map(|c| c.len()).max().unwrap_or(0);
		let mut avoid: Vec<i64> = vec![r1, r2, ks, kg, sb_slot, sc_slot];
		avoid.extend_from_slice(&bw_slots);
		avoid.extend_from_slice(&kfrag);
		avoid.extend_from_slice(&st_slots);
		avoid.extend_from_slice(&cap_slots);
		let (d1, d2) = vmgen::v15::decoy_slots(max_len, &avoid);
		let (scaffold_fields, fc) = vmgen::v15::scaffold(
			&mut rng,
			&interp_src,
			&vm_name,
			&carrier_bytes,
			r1,
			r2,
			ks,
			kg,
			d1,
			d2,
			&program.carrier,
			&bw_slots,
			(sb_slot, sc_slot),
			&cap_slots,
			&kfrag,
			&st_slots,
			&ttable.globals,
			opts.guard,
			program.um_init,
			program.um_mul,
			program.um_expected,
		);
		let mut exclude: Vec<i64> = vec![r1, r2, ks, kg, d1, d2, sb_slot, sc_slot];
		exclude.extend_from_slice(&bw_slots);
		exclude.extend_from_slice(&kfrag);
		exclude.extend_from_slice(&st_slots);
		exclude.extend_from_slice(&cap_slots);
		let mut scaf_str_keys: Vec<String> = Vec::new();
		for f in &scaffold_fields {
			if let ast::TableField::Key { key: ast::Expr::Str { bytes, .. }, .. } = f {
				scaf_str_keys.push(String::from_utf8_lossy(bytes).into_owned());
			}
		}
		let mut fields = vmgen::v15::module_fields(
			&mut rng,
			&exclude,
			slot_pool.len() as i64,
			&cap_slots,
			&scaf_str_keys,
		);
		fields.extend(scaffold_fields);
		rng.shuffle(&mut fields);
		let module = ast::Expr::Table { fields };
		let root_name = "rt".to_string();
		let root_ref = || ast::Expr::Ident {
			name: root_name.clone(),
			sym: None,
		};
		let mut shell_block = ast::Block {
			stmts: vec![
				ast::Stmt::Local {
					names: vec![root_name.clone()],
					syms: vec![0],
					values: vec![Some(module)],
				},
				ast::Stmt::Return(vec![ast::Expr::Call {
					func: Box::new(ast::Expr::Method {
						obj: Box::new(root_ref()),
						name: fc,
						args: Vec::new(),
					}),
					args: vec![ast::Expr::Vararg],
				}]),
			],
		};
		let mut shell_table = symtab::resolve(&mut shell_block);
		mangle::mangle_v15_compact(&shell_block, &mut shell_table, &mut rng)
			.map_err(|e| format!("compact-name allocation: {e}"))?;

		if vm_raw {
			return Ok(printer::print_chunk_luau(&shell_table, &shell_block));
		}

		let out = printer::print_chunk_luau(&shell_table, &shell_block);
		if !opts.minify {
			return Ok(format!("\n{};", out.trim_end_matches('\n')));
		}
		let m = minify::minify(&out, luau).map_err(|e| format!("minify: {}", e))?;
		Ok(format!("\n{};", m.trim_end_matches('\n')))
	})();

	match result {
		Ok(out) => match &opts.output {
			Some(path) => match std::fs::write(path, out) {
				Ok(()) => {}
				Err(e) => {
					eprintln!("error: cannot write {}: {}", path, e);
					return ExitCode::FAILURE;
				}
			},
			None => print!("{}", out),
		},
		Err(e) => {
			eprintln!("error: {}", e);
			return ExitCode::FAILURE;
		}
	}
	ExitCode::SUCCESS
}
