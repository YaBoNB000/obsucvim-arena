
use crate::ast::{self, Expr, TableField};
use crate::parser;
use crate::rng::Rng;
use crate::vmgen::caps::ScaffoldPrim;

/// `("")["char"](<codes...>)` — builds a name from numeric char codes
/// using only the documented bootstrap anchor (the string literal
/// `"char"` on the empty-string metatable). No readable name survives.
fn char_call(name: &str) -> Expr {
	Expr::Call {
		func: Box::new(Expr::Index {
			obj: Box::new(Expr::Str { bytes: Vec::new(), is_binary: false }),
			idx: Box::new(Expr::Str { bytes: b"char".to_vec(), is_binary: false }),
		}),
		args: name
			.bytes()
			.map(|b| Expr::Num { value: b as f64, isfloat: false })
			.collect(),
	}
}

/// `_G[<char codes for name>]` — global resolved through the `_G`
/// bootstrap anchor with a numeric-code name.
fn sealed_global(name: &str) -> Expr {
	Expr::Index {
		obj: Box::new(Expr::Ident { name: "_G".to_string(), sym: None }),
		idx: Box::new(char_call(name)),
	}
}

fn dot_value(path: &str) -> Expr {
	// invariant: path comes from the static v15 template table and always contains a dot
	let (lib, name) = path.split_once('.').unwrap();
	if lib == "string" && matches!(name, "byte" | "sub" | "char") {
		// Core string primitives keep bypassing the replaceable
		// library table (capability contract), now with sealed names.
		return Expr::Index {
			obj: Box::new(Expr::Str { bytes: Vec::new(), is_binary: false }),
			idx: Box::new(char_call(name)),
		};
	}
	// Library members resolve through the environment anchor with
	// numeric-code names: no `bit32.bxor` / `table.concat` style
	// readable member path appears in the artifact.
	Expr::Index {
		obj: Box::new(sealed_global(lib)),
		idx: Box::new(char_call(name)),
	}
}

/// Advance the 28-bit per-chunk word keystream state.
///
/// All intermediates stay far below 2^53 so Lua f64 arithmetic is bit-exact:
/// `km < 2^20`, `state < 2^28` -> `km * state < 2^48 < 2^53`;
/// `kc < 2^28`; `word_idx * 17` for any realistic chunk (< 2^20 words) `< 2^25`.
fn step_chunk_state(state: i64, km: i64, kc: i64, word_idx: i64) -> i64 {
	(km * state + kc + word_idx * 17).rem_euclid(268_435_456)
}

/// Derive a 4-byte mask from the 28-bit rolling word state.
///
/// Every product is provably < 2^53:
/// `(state % 16384) * (state / 16384) < 2^28`, `x < 2^28`,
/// `x * 257 < 2^37`, `(x % 256) * 3 < 2^10`.
fn word_mask_4(state: i64) -> [u8; 4] {
	let mut x = (state + (state % 16_384) * (state / 16_384)) % 268_435_456;
	x = (x * 257 + x / 65_536) % 268_435_456;
	[
		(x % 256) as u8,
		((x / 256) % 256) as u8,
		((x / 65_536) % 256) as u8,
		(((x / 16_777_216) % 256) ^ (((x % 256) * 3) % 256)) as u8,
	]
}

/// Encode a chunk body with the Phase-3.1 per-word rolling 28-bit keystream.
///
/// `ks_const` is the post-chain/post-LCG chunk state (same value the Lua leaf
/// receives from `b[kg](b)`). Each 4-byte word advances the state via
/// `step_chunk_state` with a 1-based chunk-local word index and XORs its bytes
/// with `word_mask_4`. Trailing bytes of the final partial word are masked
/// individually; inter-word padding to 4 bytes is appended by the caller.
fn encode_chunk_words(chunk: &[u8], ks_const: i64, km_w: i64, kc_w: i64) -> Vec<u8> {
	let mut wstate = ks_const;
	let mut xb: Vec<u8> = Vec::with_capacity(chunk.len() + 4);
	for (wi, plain_w) in chunk.chunks(4).enumerate() {
		wstate = step_chunk_state(wstate, km_w, kc_w, wi as i64 + 1);
		let m4 = word_mask_4(wstate);
		for (bi, &c) in plain_w.iter().enumerate() {
			xb.push(c ^ m4[bi]);
		}
	}
	xb
}

/// Quadratic/non-linear outer BW word mask key (mod 2^32).
///
/// Bounds (all < 2^53):
/// `bm0_28 < 2^28`; `bc0_20 < 2^20`; with a global word index `g < 2^20`
/// `g * bc0_20 < 2^40`; `(g % 65536)^2 % 65536 < 2^16`, `* 257 < 2^25`;
/// `t < 2^28`; `(t % 16384) * (t / 16384) < 2^28`; `y * 257 < 2^37`;
/// `y * 65536 < 2^44`, final half-product `< 2^25`.
fn bw_word_key(bm0: i64, bc0: i64, g: i64) -> i64 {
	let bm0_28 = bm0 % 268_435_456;
	let bc0_20 = (bc0 % 1_048_575) | 1;
	let gm = g % 65_536;
	let t = (bm0_28 + g * bc0_20 + ((gm * gm) % 65_536) * 257) % 268_435_456;
	let y = (t + (t % 16_384) * (t / 16_384)) % 268_435_456;
	let y = (y * 257 + y / 65_536) % 268_435_456;
	let lo = y % 65_536;
	let hi = y / 65_536;
	(y * 65_536 + (lo * 257 + hi * 3) % 65_536) % 4_294_967_296
}

fn parse_expr(src: &str) -> Expr {
	let chunk = format!("local _ = {}", src);
	let mut block = match parser::parse(&chunk, true) {
		Ok(b) => b,
		Err(e) => {
			eprintln!("v15 emitter bug: {:?}\nsource:\n{}", e, chunk);
			// invariant: the v15 template sources are static strings that parse by construction
			panic!("v15 static source")
		}
	};
	// invariant: the v15 template source always contains at least one statement
	match block.stmts.pop().unwrap() {
		// invariant: the v15 template source ends with a single local declaration carrying one value
		ast::Stmt::Local { mut values, .. } => values.pop().unwrap().unwrap(),
		// invariant: the v15 template source ends with a local declaration by construction
		_ => unreachable!(),
	}
}

fn lcg_factory(rng: &mut Rng, states: usize) -> Expr {
	let cell = "b[1][4][b[1][7]]";
	let step = |rng: &mut Rng, cell: &str| -> String {
		let m = rng.int(100_001, 1_100_001);
		let c = rng.int(1_000_000, 268_000_000);
		format!("({m}*{cell}+{c})%268435456", m = m, cell = cell, c = c)
	};
	let mut body = String::from("local u=0;while true do ");
	for s in 0..states {
		if s == 0 {
			body.push_str("if u<=0 then ");
		} else {
			body.push_str(&format!("elseif u<={} then ", s));
		}
		body.push_str(&format!("{cell}={v};", cell = cell, v = step(rng, cell)));
		body.push_str(&format!(
			"{cell},u={v},{ns};",
			cell = cell,
			v = step(rng, cell),
			ns = s + 1
		));
	}
	body.push_str("else return;end;end");
	let params = if states >= 2 { "b,_p1,_p2,u" } else { "b,_p1" };
	let src = format!(
		"function({params})return function() {body} end end",
		params = params,
		body = body
	);
	parse_expr(&src)
}

pub fn module_fields(
	rng: &mut Rng,
	exclude: &[i64],
	slot_max: i64,
	cap_slots: &[i64; 6],
	avoid_field_names: &[String],
) -> Vec<TableField> {
	let top = std::cmp::max(126, slot_max);
	let mut slots: Vec<i64> = (1..=top)
		.filter(|n| !exclude.contains(n) && !cap_slots.contains(n))
		.collect();
	rng.shuffle(&mut slots);
	let mut it = slots.into_iter();
	let mut fields: Vec<TableField> = Vec::new();

	// Capability-scoped scaffold bindings: emit ONLY the 6 primitives actually
	// consumed by the v15 chunk stream-cipher unmasker and 32-bit multiplier.
	for (prim, &slot) in ScaffoldPrim::ALL.iter().zip(cap_slots.iter()) {
		let path = prim.lua_expr();
		let value = if path.contains('.') {
			dot_value(path)
		} else {
			Expr::Ident {
				name: path.to_string(),
				sym: None,
			}
		};
		fields.push(TableField::Key {
			key: Expr::Num {
				value: slot as f64,
				isfloat: false,
			},
			value,
		});
	}
	for states in [2usize, 3usize] {
		// invariant: the slot-name iterator is sized to the number of static slots consumed here
		let n = it.next().unwrap();
		fields.push(TableField::Key {
			key: Expr::Num {
				value: n as f64,
				isfloat: false,
			},
			value: lcg_factory(rng, states),
		});
	}
	{
		// invariant: the slot-name iterator is sized to the number of static slots consumed here
		let n = it.next().unwrap();
		fields.push(TableField::Key {
			key: Expr::Num {
				value: n as f64,
				isfloat: false,
			},
			value: Expr::Num {
				value: 0.0,
				isfloat: false,
			},
		});
	}

	// Field values are runtime literals (type names, metamethod keys,
	// format/pattern text): emit them as numeric char-code calls so no
	// readable value appears in the artifact (plaintext-surface repair).
	let named_str = |name: &str, val: &str| TableField::Key {
		key: Expr::Str {
			bytes: name.as_bytes().to_vec(),
			is_binary: false,
		},
		value: char_call(val),
	};
	let mut dnm = Names::new(rng);
	let avoid_inner: Vec<&str> = avoid_field_names.iter().map(String::as_str).collect();
	let mut take_fresh = |dnm: &mut Names| -> String {
		// Helper string fields and scaffold method fields share one table
		// literal; a duplicate key would let the later field overwrite the
		// handler (or vice versa) and break dispatch at runtime.
		let avoid_refs: Vec<&str> = avoid_inner.clone();
		dnm.take_avoid(&avoid_refs)
	};
	for (val, is_bool) in [
		(Some("n"), false),
		(Some("__index"), false),
		(Some(": "), false),
		(Some("?"), false),
		(Some("string"), false),
		(Some(":(%d+)[:\r\n]"), false),
		(None, true),
	] {
		let k = take_fresh(&mut dnm);
		if is_bool {
			fields.push(TableField::Key {
				key: Expr::Str { bytes: k.into_bytes(), is_binary: false },
				value: Expr::Bool { value: false },
			});
		} else {
			fields.push(named_str(&k, val.unwrap()));
		}
	}
	fields.push(TableField::Key {
		key: Expr::Str { bytes: take_fresh(&mut dnm).into_bytes(), is_binary: false },
		value: Expr::Table { fields: Vec::new() },
	});
	{
		let count = rng.int(4, 12) as usize;
		let elems: Vec<TableField> = (0..count)
			.map(|_| TableField::Array(Expr::Num {
				value: rng.int(0, 4_294_967_295) as f64,
				isfloat: false,
			}))
			.collect();
		fields.push(TableField::Key {
			key: Expr::Str { bytes: take_fresh(&mut dnm).into_bytes(), is_binary: false },
			value: Expr::Table { fields: elems },
		});
	}

	rng.shuffle(&mut fields);
	fields
}

struct Names {
	pool: Vec<String>,
	fallback: usize,
	reserved: std::collections::HashSet<String>,
}

impl Names {
	fn new(rng: &mut Rng) -> Names {
		let mut pool = Vec::new();
		let singles: Vec<&str> = vec![
			"a", "c", "d", "e", "f", "g", "i", "j", "k", "l", "m", "n",
			"o", "p", "q", "r", "t", "u", "v", "w", "x", "y", "z", "A",
			"B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M",
			"N", "O", "P", "Q", "R", "S", "T", "U", "V", "W", "X", "Y",
			"Z", "_",
		];
		for b in singles.iter() {
			pool.push(b.to_string());
			pool.push(format!("{}L", b));
			pool.push(format!("{}C", b));
		}
		for a in singles.iter() {
			for b in singles.iter() {
				pool.push(format!("{}{}", a, b));
			}
		}
		rng.shuffle(&mut pool);
		let reserved = [
			"AL", "BL", "EL", "PL", "QL", "XC", "cL", "dL", "gL", "RC",
			"pC", "h", "s", "b", "do", "if", "in", "or",
		];
		pool.retain(|n| !reserved.contains(&n.as_str()));
		const KW: &[&str] = &[
			"and", "break", "do", "else", "elseif", "end", "false", "for",
			"function", "if", "in", "local", "nil", "not", "or", "repeat",
			"return", "then", "true", "until", "while", "continue",
		];
		pool.retain(|n| {
			!KW.contains(&n.as_str())
				&& !KW.contains(&(n.clone() + "t").as_str())
				&& !KW.contains(&(n.clone() + "o").as_str())
				&& !KW.contains(&(n.clone() + "i").as_str())
		});
		let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
		pool.retain(|n| seen.insert(n.clone()));
		Names { pool, fallback: 0, reserved: std::collections::HashSet::new() }
	}
	fn reserve(&mut self, names: &[String]) {
		for n in names {
			self.reserved.insert(n.clone());
		}
		self.pool.retain(|n| !self.reserved.contains(n));
	}
	fn take(&mut self) -> String {
		match self.pool.pop() {
			Some(n) => n,
			None => {
				self.fallback += 1;
				let mut cand = format!("vN{}", self.fallback);
				while self.reserved.contains(&cand) {
					self.fallback += 1;
					cand = format!("vN{}", self.fallback);
				}
				cand
			}
		}
	}
	fn take_avoid(&mut self, forbidden: &[&str]) -> String {
		let mut stashed: Vec<String> = Vec::new();
		let result = loop {
			match self.pool.pop() {
				Some(n) if !forbidden.contains(&n.as_str()) => break n,
				Some(n) => stashed.push(n),
				None => {
					self.fallback += 1;
					let mut cand = format!("vN{}", self.fallback);
					while self.reserved.contains(&cand)
						|| forbidden.contains(&cand.as_str())
					{
						self.fallback += 1;
						cand = format!("vN{}", self.fallback);
					}
					break cand;
				}
			}
		};
		self.pool.extend(stashed);
		result
	}
}

/// Wrap a dispatch leaf in a genuine runtime state invariant (or leave it
/// unwrapped when binary-tree dispatch bounds already isolate `st`).
/// Never emits algebraically constant identities (`x^2 >= 0`, `(x*x+x)%2 == 0`, etc.).
fn state_guard_wrap(
	st: i64,
	code: String,
	rng: &mut crate::rng::Rng,
	vname: &str,
	sumslot: usize,
	auxslot: usize,
	sdone: i64,
) -> String {
	if rng.int(0, 9) < 5 {
		return code;
	}
	const MODS: [i64; 6] = [7, 11, 13, 17, 19, 23];
	let m = MODS[rng.int(0, 5) as usize];
	let k = rng.int(2, m - 1);
	let c = rng.int(1, 89);
	let rem = (st * k + c).rem_euclid(m);
	match rng.int(0, 3) {
		0 => format!(
			"if ({v}*{k}+{c})%{m}=={rem} then {code} else {v}={sdone} end",
			v = vname,
		),
		1 => format!(
			"if C[{auxslot}]+{v}>={st} then {code} else {v}={sdone} end",
			v = vname,
		),
		2 => {
			let wrong = (rem + rng.int(1, m - 1)).rem_euclid(m);
			format!(
				"if ({v}*{k}+{c})%{m}~={wrong} then {code} else C[{auxslot}]={v};{v}={sdone} end",
				v = vname,
			)
		}
		_ => {
			let wrong_v = st * k + rng.int(1, 29);
			format!(
				"if C[{sumslot}]>=0 and {v}*{k}~={wrong_v} then {code} else {v}={sdone} end",
				v = vname,
			)
		}
	}
}

/// Generate a polymorphic outer-machine staging step with varied arity (`5..=9`),
/// genuine rolling-register updates, and randomized return-tuple permutation.
#[allow(clippy::too_many_arguments)]
fn gen_filler_staging(
	fi: usize,
	ret: i64,
	nm: &mut Names,
	rng: &mut Rng,
	sumslot: usize,
	auxslot: usize,
	cap_slots: &[i64; 6],
	r_slot: i64,
	decoy_a: i64,
	decoy_b: i64,
) -> String {
	// Keep ~70% of staging functions at arity >= 7 (7, 8, or 9 formal params)
	// while ~30% use 5 or 6 formal params for genuine wrapper signature diversity.
	let extra_regs: usize = match fi % 10 {
		0 => 3, // total 5 params: (b, C, r0, r1, r2)
		1 | 2 => 4, // total 6 params
		3..=6 => 5, // total 7 params
		7 | 8 => 6, // total 8 params
		_ => 7, // total 9 params
	};
	let mut regs: Vec<String> = (0..extra_regs)
		.map(|_| nm.take_avoid(&["b", "C", "Q", "R", "d", "i"]))
		.collect();
	rng.shuffle(&mut regs);
	let params_csv = regs.join(",");

	// Note on outer-machine calling convention:
	// `lhs6` = `sv, s1, s2, s3, s4, s5` and steps return `ret, C, a0, a1, a2, a3, a4`,
	// so after step 1 `s1` (`regs[0]`) holds `C` while `s2..s5` (`regs[1..=4]`) hold
	// rolling integers. Always operate on `regs[1]`/`regs[2]` and emit integers in `ret_regs`.
	let r0 = &regs[1];
	let r1 = &regs[2];
	let r2 = if regs.len() > 3 { &regs[3] } else { &regs[1] };
	let int_pool: Vec<String> = regs[1..]
		.iter()
		.take(4)
		.cloned()
		.collect();
	let mut ret_regs: Vec<String> = (0..5)
		.map(|i| int_pool[i % int_pool.len()].clone())
		.collect();
	rng.shuffle(&mut ret_regs);

	let k1 = rng.int(3, 251);
	let k2 = rng.int(5, 509);
	let m1 = [4093i64, 8191, 16381, 32749, 65521][rng.int(0, 4) as usize];
	let tmp = nm.take_avoid(&["b", "C", "i"]);

	let body = match fi % 10 {
		0 => {
			ret_regs[0] = tmp.clone();
			format!(
				"local {tmp}=(({r0}+{r1})%{m1}<{thr})and {da} or {db};{tmp}=({tmp}+{r2}*{k1})%65536;",
				thr = m1 / 2,
				da = decoy_a,
				db = decoy_b,
			)
		}
		1 => {
			format!(
				"if ({r0}+{k1})%7<{thr} then {r0}+={k2} else {r1}=({r1}+{r2}+{k1})%{m1} end;",
				thr = rng.int(2, 5),
			)
		}
		2 => {
			ret_regs[1] = tmp.clone();
			format!(
				"local {tmp}=if {r0}>{r1} then ({r0}-{r1}+{k1})%{m1} else ({r1}-{r0}+{k2})%{m1};",
			)
		}
		3 => {
			let steps = rng.int(2, 4);
			ret_regs[0] = tmp.clone();
			format!(
				"local {tmp}={r0}%4096;for i=1,{steps} do {tmp}=({tmp}*{k1}+{r1}+i)%{m1} end;",
			)
		}
		4 => {
			let lim = rng.int(3, 9);
			let stp = rng.int(2, 5);
			ret_regs[2] = tmp.clone();
			format!(
				"local {tmp}={r0}%16+{lim};while {tmp}>{lim} do {tmp}-={stp};{r1}=({r1}+{tmp})%65536 end;",
			)
		}
		5 => {
			let dsel = nm.take_avoid(&["b", "C", "i", &tmp]);
			ret_regs[0] = tmp.clone();
			format!(
				"local {dsel}=(C[{sumslot}]~={r0})and {da} or {db};local {tmp}=((b[{r_slot}][1] or 0)%65536+{r1}+{dsel})%{m1};",
				da = decoy_a,
				db = decoy_b,
			)
		}
		6 => {
			let r_mod = rng.int(5, 11);
			format!(
				"if {r0}%{r_mod}==0 then {r0}=({r0}+{k1})%65536 elseif {r1}%3==1 then {r1}+={k2} else {r2}=({r2}+{r0})%{m1} end;",
			)
		}
		7 => {
			format!(
				"do local {tmp}=(({r0}~={r1})and {da} or {db});{r0}={r1};{r1}=({tmp}+{r2}*{k1})%{m1} end;",
				da = decoy_a,
				db = decoy_b,
			)
		}
		8 => {
			let bxor_slot = cap_slots[1];
			let dsel = nm.take_avoid(&["b", "C", "i", &tmp]);
			ret_regs[0] = tmp.clone();
			format!(
				"local {dsel}=(C[{auxslot}]==0)and {da} or {db};local {tmp}=b[{bxor_slot}]({r0}%65536,({r1}+{dsel})%65536);",
				da = decoy_a,
				db = decoy_b,
			)
		}
		_ => {
			ret_regs[0] = format!("({}+{})%{}", r1, k1, m1);
			ret_regs[3] = format!("({}+{})%65536", r0, k2);
			String::new()
		}
	};

	format!(
		"function(b,C,{params}) {body}return {ret},C,{rets} end",
		params = params_csv,
		body = body,
		ret = ret,
		rets = ret_regs.join(","),
	)
}

// 惰性局部（V-06/V-07 修复）：所有形态都探测一个运行期槽（C[slot]），
// 因此形态各异但都不可静态常量折叠；值本身不被任何后续代码使用。
fn idle_val(rng: &mut crate::rng::Rng, probe: &str, a: i64, b: i64) -> String {
	match rng.int(0, 4) {
		0 => format!("({probe}~=nil)and {a} or {b}"),
		1 => format!("({b})+(if {probe}==nil then 0 else {a}-{b})"),
		2 => format!("(({probe}~=nil)and {a} or {b})"),
		_ => format!("({b})+(({probe}~=nil)and({a}-{b})or 0)"),
	}
}

fn idle_local(rng: &mut crate::rng::Rng, name: &str, probe: &str, a: i64, b: i64) -> String {
	match rng.int(0, 3) {
		0 => format!("local {name}={};", idle_val(rng, probe, a, b)),
		1 => format!("local {name};if {probe}==nil then {name}={b} else {name}={a} end;"),
		2 => format!("local {name}={b};if {probe}~=nil then {name}={a} end;"),
		_ => {
			let tmp = ["_t", "_u", "_v"]
				.into_iter()
				.find(|&cand| cand != name && cand != probe)
				.unwrap_or("_w");
			format!("local {name};do local {tmp}={probe};{name}=({tmp}==nil)and {b} or {a} end;")
		}
	}
}

fn dispatch_tree(
	vname: &str,
	leaves: &[(i64, String)],
	lo: usize,
	hi: usize,
) -> String {
	if hi - lo == 1 {
		// Exact-state leaf: the threshold tree only narrows the search, so
		// a value that lands here without equalling the leaf state is a
		// corrupt transition and fails closed (bounded boolean-index
		// fault) instead of executing the wrong staging step.
		return format!(
			"if {}=={} then {} else local _ivz=false _ivz=_ivz[_ivz] end",
			vname, leaves[lo].0, leaves[lo].1
		);
	}
	let mid = (lo + hi) / 2;
	let thr = leaves[mid - 1].0;
	format!(
		"if {}<={} then {} else {} end",
		vname,
		thr,
		dispatch_tree(vname, leaves, lo, mid),
		dispatch_tree(vname, leaves, mid, hi)
	)
}

pub const CHUNKS: usize = 5;

pub const BW_SLOT_WORDS: usize = 90;

pub fn decoy_slots(max_carrier_len: usize, avoid: &[i64]) -> (i64, i64) {
	let mut d1 = max_carrier_len as i64 + 500;
	let mut d2 = d1 + 1;
	while avoid.contains(&d1) {
		d1 += 2;
	}
	while avoid.contains(&d2) || d2 == d1 {
		d2 += 2;
	}
	(d1, d2)
}

fn draw_state_names(nm: &mut Names) -> [String; 6] {
	const FIXED: &[&str] = &[
		"b", "C", "u", "z", "Z", "o", "w", "K", "G", "q", "M", "F", "H",
		"E", "J", "B",
	];
	let mut forbid: Vec<String> = FIXED.iter().map(|s| s.to_string()).collect();
	let mut out: Vec<String> = Vec::new();
	for _ in 0..6 {
		let fs: Vec<&str> = forbid.iter().map(|s| s.as_str()).collect();
		let n = nm.take_avoid(&fs);
		forbid.push(n.clone());
		out.push(n);
	}
	// invariant: the loop above pushes exactly six names
	out.try_into().unwrap()
}

fn st_pair_expr(
	st1: &mut [i64],
	st2: &mut [i64],
	f1: &mut Vec<usize>,
	f2: &mut Vec<usize>,
	s0: i64,
	s1slot: i64,
	v: i64,
	rng: &mut Rng,
) -> String {
	let e1 = if v > 0 { rng.int(0, v) } else { 0 };
	let e2 = v - e1;
	let p1 = f1.pop().unwrap_or_else(|| crate::limits::fatal("input exceeds compiler limit: st table exhaustion"));
	let p2 = f2.pop().unwrap_or_else(|| crate::limits::fatal("input exceeds compiler limit: st table exhaustion"));
	st1[p1] = e1;
	st2[p2] = e2;
	format!("(b[{}][{}]+b[{}][{}])", s0, p1 + 1, s1slot, p2 + 1)
}

#[allow(clippy::too_many_arguments)]
pub fn scaffold(
	rng: &mut Rng,
	interp_src: &str,
	vm_name: &str,
	carriers: &[Vec<u8>],
	runner1: i64,
	runner2: i64,
	ks_slot: i64,
	kg_slot: i64,
	decoy1: i64,
	decoy2: i64,
	carrier: &crate::vmgen::isa::Carrier,
	bw_slots: &[i64],
	prim_extra: (i64, i64),
	cap_slots: &[i64; 6],
	kfrag: &[i64],
	st_slots: &[i64],
	interp_globals: &[String],
	guard: bool,
	um_init: i64,
	um_mul: i64,
	um_expected: i64,
) -> (Vec<TableField>, String) {
	let carrier_tokens: &[String] = &carrier.tokens;
	let mut nm = Names::new(rng);
	nm.reserve(interp_globals);
	let state = draw_state_names(&mut nm);
	let sv = state[0].clone();
	let rhs5 = format!(
		"{},{},{},{},{}",
		state[1], state[2], state[3], state[4], state[5]
	);
	let lhs6 = format!("{},{}", sv, rhs5);
	let leaf = |name: &str| {
		format!("{lhs6}=b:{name}(C,{rhs5});continue;")
	};
let fc = nm.take();
let init = nm.take();
let xl = nm.take();
let init2 = nm.take();
	let init3 = nm.take();
let mul = nm.take();
let modulo = nm.take();
let loop_name = nm.take();
let ctl = nm.take();
let ehandler = nm.take();
let v1h = nm.take();
let v2h = nm.take();

	let n = carriers.len();

	let ks_seed: i64 = rng.int(1_048_576, 268_435_455);
	let lcm = |rng: &mut Rng| rng.int(1_048_577, 33_000_001) | 1;
	let lcc = |rng: &mut Rng| rng.int(1_048_576, 268_000_000) | 1;
	let (km1, kc1) = (lcm(rng), lcc(rng));
	let (km2, kc2) = (lcm(rng), lcc(rng));
	let (km3, kc3) = (lcm(rng), lcc(rng));
	// Phase 3.1 chunk keystream parameters. Both are injected into chunk
	// leaves through the existing st-pair fragments (m1 / c2) rather than as
	// literals. km_w is odd and < 2^20; kc_w is < 2^28.
	let km_w = (km1 & 0xF_FFFF) | 1;
	let kc_w = kc2;
	crate::vmgen::manifest_key("KS_SEED", ks_seed as u64);
	crate::vmgen::manifest_key("KG_M1", km1 as u64);
	crate::vmgen::manifest_key("KG_C1", kc1 as u64);
	crate::vmgen::manifest_key("KG_M2", km2 as u64);
	crate::vmgen::manifest_key("KG_C2", kc2 as u64);
	crate::vmgen::manifest_key("KG_M3", km3 as u64);
	crate::vmgen::manifest_key("KG_C3", kc3 as u64);
	let mut ks_state: i64 = ks_seed;
	let split_field = |v: i64, rng: &mut Rng| -> Expr {
		let num = |n: i64| Expr::Num { value: n as f64, isfloat: false };
		if rng.int(0, 1) == 0 {
			let d = rng.int(10_000_000, 99_999_999);
			Expr::Bin {
				op: ast::BinOp::Sub,
				l: Box::new(num(v + d)),
				r: Box::new(num(d)),
			}
		} else {
			let a = rng.int(100, 9_999);
			let m = rng.int(17, 999);
			let c = a * m - v;
			Expr::Bin {
				op: ast::BinOp::Sub,
				l: Box::new(Expr::Bin {
					op: ast::BinOp::Mul,
					l: Box::new(num(a)),
					r: Box::new(num(m)),
				}),
				r: Box::new(num(c)),
			}
		}
	};
	let ks_frag_a = rng.int(0, 268_435_455);
	// Obfuscator-Hardening Mod 5.2: the two fragments sum to
	// (ks_seed - um_expected), not to ks_seed. The dispatch prologue
	// (see the loop function below) probes the live environment —
	// hash31 of `debug.info(loadstring, "s")`, resolved entirely
	// through char-code names — and adds the result into the ks
	// state slot before the first chunk key is drawn. A faithful
	// environment reproduces the build's `um_expected` (the dynamic
	// `um_init`/`um_mul` fold of "[C]"; the canonical hash-31
	// constant is 89621) and the keystream is exact; skipping,
	// mocking, or a wrong-type/non-nil probe leaves every chunk key
	// wrong, binding Layer 1 to the same environment evidence as the
	// Layer-2 `pb`/EUM consumers.
	let ks_frag_b =
		(ks_seed - um_expected - ks_frag_a).rem_euclid(268_435_456);
	let mut st1: Vec<i64> = (0..48).map(|_| rng.int(1_000_000, 4_294_967_295)).collect();
	let mut st2: Vec<i64> = (0..48).map(|_| rng.int(1_000_000, 4_294_967_295)).collect();
	let mut st1_free: Vec<usize> = {
		let mut v: Vec<usize> = (0..48).collect();
		rng.shuffle(&mut v);
		v
	};
	let mut st2_free: Vec<usize> = {
		let mut v: Vec<usize> = (0..48).collect();
		rng.shuffle(&mut v);
		v
	};

	let chunked: Vec<Vec<Vec<u8>>> = carriers
		.iter()
		.map(|c| {
			let base = c.len() / CHUNKS;
			let rem = c.len() % CHUNKS;
			let mut out = Vec::new();
			let mut s = 0;
			for i in 0..CHUNKS {
				let len = base + if i < rem { 1 } else { 0 };
				out.push(c[s..s + len].to_vec());
				s += len;
			}
			out
		})
		.collect();

	let vmslot = n * CHUNKS + 1;
	let entryslot = vmslot + 1;
	let sumslot = entryslot + 1;
	let verifyslot = sumslot + 1;
	let auxslot = verifyslot + 1;

	const MIN_STAGING: usize = 12;
	let natural = n * (1 + CHUNKS);
	let filler = if natural < MIN_STAGING { MIN_STAGING - natural } else { 0 };
	let nsteps = natural + filler + 4;
	let need = (nsteps + 1) as i64;
	let mut ids: Vec<i64> = (3..=236).collect();
	if (ids.len() as i64) < need {
		ids.extend(237..=236 + need);
	}
	rng.shuffle(&mut ids);
	let mut states: Vec<i64> = ids[..need as usize].to_vec();
	states.sort();
	let sdone = states[nsteps as usize];

	let mut fields: Vec<TableField> = Vec::new();
	let mut leaves: Vec<(i64, String)> = Vec::new();
	let named = |name: String, value: Expr| TableField::Key {
		key: Expr::Str {
			bytes: name.into_bytes(),
			is_binary: false,
		},
		value,
	};
	let slotted = |slot: i64, value: Expr| TableField::Key {
		key: Expr::Num {
			value: slot as f64,
			isfloat: false,
		},
		value,
	};
	fields.push(slotted(ks_slot, split_field(ks_frag_a, rng)));
	fields.push(slotted(kfrag[0], split_field(ks_frag_b, rng)));
	// Fragment expressions are generated once here (same order as before) and
	// reused by the chunk leaves: km_w is derived from the m1 pair and kc_w
	// from the c2 pair, so neither key ever appears as a bare literal.
	let kg_m1 = st_pair_expr(&mut st1, &mut st2, &mut st1_free, &mut st2_free, st_slots[0], st_slots[1], km1, rng);
	let kg_c1 = st_pair_expr(&mut st1, &mut st2, &mut st1_free, &mut st2_free, st_slots[0], st_slots[1], kc1, rng);
	let kg_m2 = st_pair_expr(&mut st1, &mut st2, &mut st1_free, &mut st2_free, st_slots[0], st_slots[1], km2, rng);
	let kg_c2 = st_pair_expr(&mut st1, &mut st2, &mut st1_free, &mut st2_free, st_slots[0], st_slots[1], kc2, rng);
	let kg_m3 = st_pair_expr(&mut st1, &mut st2, &mut st1_free, &mut st2_free, st_slots[0], st_slots[1], km3, rng);
	let kg_c3 = st_pair_expr(&mut st1, &mut st2, &mut st1_free, &mut st2_free, st_slots[0], st_slots[1], kc3, rng);
	fields.push(slotted(
		kg_slot,
		parse_expr(&format!(
			"function(b) local x=b[{ks}];if b[{fb}]~=nil then x=(x+b[{fb}])%268435456;b[{ks}]=x;b[{fb}]=nil end;local u=0;while true do if u<=0 then x=(x*{m1}+{c1})%268435456;u=1 elseif u<=1 then local y=(x*{m2}+{c2})%268435456;x=y;u=2 else local z=(x*{m3}+{c3})%268435456;b[{ks}]=z;return z end end end",
			ks = ks_slot,
			fb = kfrag[0],
			m1 = kg_m1,
			c1 = kg_c1,
			m2 = kg_m2,
			c2 = kg_c2,
			m3 = kg_m3,
			c3 = kg_c3,
		)),
	));
	let mut fillers: Vec<String>;
	let mut state_i = 0usize;
	let step = |i: &mut usize| -> (i64, i64) {
		let d = states[*i];
		let r = states[*i + 1];
		*i += 1;
		(d, r)
	};

	let init_regs: [i64; 5] = [
		rng.int(17, 16381),
		rng.int(19, 16381),
		rng.int(23, 16381),
		rng.int(29, 16381),
		rng.int(31, 16381),
	];
	fields.push(named(
		init.clone(),
		parse_expr(&format!(
			"function(b,...) return true,{},{},{},{},{},{},nil,nil,nil,nil,nil end",
			states[0], init_regs[0], init_regs[1], init_regs[2], init_regs[3], init_regs[4]
		)),
	));
	fields.push(named(
		init2.clone(),
		parse_expr(&format!(
			"function(b,...) return true,{},nil,nil,nil,nil,nil,nil,nil,nil end",
			sdone + 1
		)),
	));
	fields.push(named(
		init3.clone(),
		parse_expr(&format!(
			"function(b,...) return true,{},nil,nil,nil,nil,nil,nil,nil,nil,nil,nil,nil,nil,nil,nil end",
			sdone + 2
		)),
	));

	let (s_band, s_bxor, s_extract, s_lshift, s_rshift, s_tcat) = (
		cap_slots[0],
		cap_slots[1],
		cap_slots[2],
		cap_slots[3],
		cap_slots[4],
		cap_slots[5],
	);
	fields.push(named(
		mul.clone(),
		parse_expr(&format!(
			"function(b,u,z) local Z=b[{s_band}]; u,z=Z(u,4294967295),Z(z,4294967295); local o,w=Z(u,65535),b[{s_rshift}]; local K,G,q=w(u,16),Z(z,65535),w(z,16); return Z(o*G+b[{s_lshift}](Z(o*q+K*G,65535),16),4294967295)%4294967296 end",
		)),
	));
	fields.push(named(
		modulo.clone(),
		parse_expr("function(b,b) return b%4294967296 end"),
	));

	fields.push(TableField::Key {
		key: Expr::Num { value: prim_extra.0 as f64, isfloat: false },
		value: dot_value("string.byte"),
	});
	fields.push(TableField::Key {
		key: Expr::Num { value: prim_extra.1 as f64, isfloat: false },
		value: dot_value("string.char"),
	});
	for &dk in &[decoy1, decoy2] {
		let dq = rng.int(1, 65_535);
		let dm = rng.int(17, 65_521) | 1;
		let dc = rng.int(1, 65_535);
		let src = format!(
			"function(b) local q={dq}; q=({dm}*q+{dc})%268435456; \
			 q=(q*{dm}+{dc})%268435456; return q end"
		);
		fields.push(slotted(dk, parse_expr(&src)));
	}


	let hb_name = nm.take();
	let alphabet = carrier.alphabet;
	let mut all_words: Vec<u32> = Vec::new();
let mut chunk_info: Vec<(usize, usize, usize)> = Vec::new();
	// Outer-layer chunk chaining: every chunk after the first mixes a
	// 28-bit polynomial hash of the previous chunk's plaintext into the
	// keystream state before advancing, so blocks can no longer be
	// decrypted independently (mirrored by the `b[fb]` feedback in the
	// generated chunk leaf functions).
	let mut prev_plain: Option<&[u8]> = None;
	for chunks in chunked.iter() {
		for chunk in chunks.iter() {
			if let Some(prev) = prev_plain {
				let mut h: i64 = 0;
				for &bv in prev.iter() {
					h = (h * 257 + bv as i64) % 268435456;
				}
				ks_state = (ks_state + h) % 268435456;
			}
			ks_state = (km1 * ks_state + kc1) % 268435456;
			ks_state = (km2 * ks_state + kc2) % 268435456;
			ks_state = (km3 * ks_state + kc3) % 268435456;
			let ks_const: i64 = ks_state;
			// Phase 3.1: per-4-byte-word rolling 28-bit state + 4-byte mask
			// (mirrored by the chunk leaf's step_chunk_state/word_mask_4 Lua).
			let mut xb: Vec<u8> = encode_chunk_words(chunk, ks_const, km_w, kc_w);
			let byte_len = xb.len();
			while xb.len() % 4 != 0 {
				xb.push(0);
			}
let start_word = all_words.len() + 1;
			for w4 in xb.chunks(4) {
				all_words.push(u32::from_le_bytes([w4[0], w4[1], w4[2], w4[3]]));
			}
			let num_words = xb.len() / 4;
			chunk_info.push((start_word, num_words, byte_len));
			prev_plain = Some(chunk.as_slice());
		}
	}
	let bm0 = rng.int(1, 4_294_967_295) as i64;
	let bc0 = (rng.int(1, 4_294_967_295) | 1) as i64;
	crate::vmgen::manifest_key("BW_M0", bm0 as u64);
	crate::vmgen::manifest_key("BW_C0", bc0 as u64);
	let bm0_a = rng.int(0, 4_294_967_295);
	let bm0_b = (bm0 - bm0_a).rem_euclid(4_294_967_296);
	let bc0_a = rng.int(0, 4_294_967_295);
	let bc0_b = (bc0_a - bc0).rem_euclid(4_294_967_296);
	fields.push(slotted(kfrag[1], split_field(bm0_a, rng)));
	fields.push(slotted(kfrag[2], split_field(bm0_b, rng)));
	fields.push(slotted(kfrag[3], split_field(bc0_a, rng)));
	fields.push(slotted(kfrag[4], split_field(bc0_b, rng)));
	let n_slots_needed = (all_words.len() + BW_SLOT_WORDS - 1) / BW_SLOT_WORDS;
	// invariant: all_words and bw_slots both derive from the static v15 template source (include_str), never from user input
	assert!(
		n_slots_needed <= bw_slots.len(),
		"not enough BW slots: need {} have {}",
		n_slots_needed,
		bw_slots.len()
	);
	let masked: Vec<u32> = all_words
		.iter()
		.enumerate()
		.map(|(gi, &w)| {
			let g = gi as i64 + 1;
			let key = bw_word_key(bm0, bc0, g);
			((w as i64 + key) % 4_294_967_296) as u32
		})
		.collect();
	for (si, slot) in bw_slots.iter().take(n_slots_needed).enumerate() {
		let lo = si * BW_SLOT_WORDS;
		let hi = masked.len().min(lo + BW_SLOT_WORDS);
		let mut chars: Vec<u8> = Vec::with_capacity((hi - lo) * 5);
		for &w in &masked[lo..hi] {
			let mut v = w;
			let mut d = [0u8; 5];
			for k in 0..5 {
				d[4 - k] = 33 + (v % 94) as u8;
				v /= 94;
			}
			chars.extend_from_slice(&d);
		}
		fields.push(TableField::Key {
			key: Expr::Num { value: *slot as f64, isfloat: false },
			value: Expr::LongStr { bytes: chars },
		});
	}
	let mut hb_bytes: Vec<u8> = Vec::new();
	let hb_len = rng.int(1_200, 3_600) as usize;
	while hb_bytes.len() < hb_len {
		hb_bytes.push(alphabet[rng.int(0, 93) as usize]);
	}
	fields.push(named(
		hb_name.clone(),
		Expr::LongStr { bytes: hb_bytes.clone() },
	));

	for (k, chunks) in chunked.iter().enumerate() {
		{
			fillers = (0..5).map(|_| nm.take_avoid(&["b", "C", "Q", "R", "d", "E", "i"])).collect();
			rng.shuffle(&mut fillers);
			let (ra, rb, rc, rd, re) = (fillers[0].as_str(), fillers[1].as_str(), fillers[2].as_str(), fillers[3].as_str(), fillers[4].as_str());
			let (st, ret) = step(&mut state_i);
			let name = nm.take();
			let ksum: usize = carriers[k].iter().map(|&b| b as usize).sum();
			crate::vmgen::manifest_key(&format!("KSUM_{}", k), ksum as u64);
			let ksum_e = st_pair_expr(
				&mut st1, &mut st2, &mut st1_free, &mut st2_free,
				st_slots[0], st_slots[1], ksum as i64, rng,
			);
			let decoy_a = states[rng.int(0, (states.len() / 2) as i64) as usize];
			let decoy_b = states[rng.int((states.len() / 2) as i64, (states.len() - 1) as i64) as usize];
			let qf = nm.take_avoid(&["b", "C", "s"]);
			let qf_src = idle_local(rng, &qf, &format!("C[{sumslot}]"), decoy_a, decoy_b);
			let src = format!(
				"function(b,C,{ra},{rb},{rc},{rd},{re}) local s=C[{sumslot}]; \
				{qf_src} \
				 C[{sumslot}]=b:{modulo}(b:{mul}(s,31)+{ksum}); \
				 return {ret},C,{rb},{rc},{rd},{re},{ra} end",
				sumslot = sumslot,
				modulo = modulo,
				mul = mul,
				ksum = ksum_e,
				ret = ret,
				ra = ra,
				rb = rb,
				rc = rc,
				rd = rd,
				re = re,
				qf_src = qf_src,
			);
			fields.push(named(name.clone(), parse_expr(&src)));
			leaves.push((
				st,
				leaf(&name),
			));
		}
		for (j, chunk) in chunks.iter().enumerate() {
			fillers = (0..5).map(|_| nm.take_avoid(&["b", "C", "Q", "R", "d", "E", "i"])).collect();
			rng.shuffle(&mut fillers);
			let (ra, rb, rc, rd, re) = (fillers[0].as_str(), fillers[1].as_str(), fillers[2].as_str(), fillers[3].as_str(), fillers[4].as_str());
			let (st, ret) = step(&mut state_i);
			let name = nm.take();
			let _ = chunk;
			let (sw, nw, blen) = chunk_info[k * CHUNKS + j];
			let ew = sw + nw - 1;
			const CH_AVOID: &[&str] = &["b", "C"];
			let nkm = nm.take_avoid(CH_AVOID);
			let nkc = nm.take_avoid(CH_AVOID);
			let nt = nm.take_avoid(CH_AVOID);
			let ng = nm.take_avoid(CH_AVOID);
			let nws = nm.take_avoid(CH_AVOID);
			let nwi = nm.take_avoid(CH_AVOID);
			let nwd = nm.take_avoid(CH_AVOID);
			let nkv = nm.take_avoid(CH_AVOID);
			let nti = nm.take_avoid(CH_AVOID);
			let nwil = nm.take_avoid(CH_AVOID);
			let nmw = nm.take_avoid(CH_AVOID);
			let ncw = nm.take_avoid(CH_AVOID);
			let nbm = nm.take_avoid(CH_AVOID);
			let nbc = nm.take_avoid(CH_AVOID);
			let nx = nm.take_avoid(CH_AVOID);
			let m4v: Vec<String> = (0..4).map(|_| nm.take_avoid(CH_AVOID)).collect();
			let ngm = nm.take_avoid(CH_AVOID);
			let nky = nm.take_avoid(CH_AVOID);
			let nkw = nm.take_avoid(CH_AVOID);
			let while_words = rng.int(0, 1) == 1;
			let divmod_bytes = rng.int(0, 1) == 1;
			let add_unmask = rng.int(0, 1) == 1;
			let trim_style = rng.int(0, 1) == 1;
			// Quadratic BW word-key derivation (mirrors bw_word_key).
			let key_src = format!(
				"local {gm}={gc}%65536;local {ky}=({bm}+{gc}*{bc}+(({gm}*{gm})%65536)*257)%268435456;{ky}=({ky}+({ky}%16384)*(({ky}-({ky}%16384))/16384))%268435456;{ky}=({ky}*257+({ky}-({ky}%65536))/65536)%268435456;local {kw}=({ky}*65536+((({ky}%65536)*257+(({ky}-({ky}%65536))/65536)*3)%65536))%4294967296;",
				gm = ngm, ky = nky, kw = nkw, bm = nbm, bc = nbc, gc = ng
			);
			let byte_emit = if divmod_bytes {
				let mut s = String::new();
				for step in 0..4usize {
					s.push_str(&format!(
						"{t}[{ti}]=b[{sc}](b[{s_bxor}]({wd}%256,{mk}));",
						t = nt, ti = nti, wd = nwd, mk = m4v[step], sc = prim_extra.1, s_bxor = s_bxor
					));
					if step < 3 {
						s.push_str(&format!("{}=({}-{}%256)/256;", nwd, nwd, nwd));
					}
					s.push_str(&format!("{}={}+1;", nti, nti));
				}
				s
			} else {
				format!(
					"{t}[#{t}+1]=b[{sc}](b[{s_bxor}]({wd}%256,{m0}),b[{s_bxor}](b[{s_ext}]({wd},8,8),{m1}),b[{s_bxor}](b[{s_ext}]({wd},16,8),{m2}),b[{s_bxor}](b[{s_ext}]({wd},24,8),{m3}));{ti}={ti}+4;",
					t = nt, ti = nti, wd = nwd, sc = prim_extra.1, s_bxor = s_bxor, s_ext = s_extract,
					m0 = m4v[0], m1 = m4v[1], m2 = m4v[2], m3 = m4v[3]
				)
			};
			// Per-word rolling 28-bit keystream state + 4-byte mask
			// (mirrors step_chunk_state / word_mask_4). `{wil}` is the
			// chunk-local 1-based word index initialised once before the
			// segment loop and advanced after every decoded word.
			let mask_src = format!(
				"{kv}=({mw}*{kv}+{cw}+{wil}*17)%268435456;local {x}=({kv}+({kv}%16384)*(({kv}-({kv}%16384))/16384))%268435456;{x}=({x}*257+({x}-({x}%65536))/65536)%268435456;local {m0}={x}%256;local {m1}=(({x}-({x}%256))/256)%256;local {m2}=(({x}-({x}%65536))/65536)%256;local {m3}=b[{sbx}](({x}-({x}%16777216))/16777216,(({x}%256)*3)%256);",
				kv = nkv, mw = nmw, cw = ncw, wil = nwil, x = nx,
				m0 = m4v[0], m1 = m4v[1], m2 = m4v[2], m3 = m4v[3], sbx = s_bxor
			);
			let word_src = if rng.int(0, 1) == 0 {
				let nco = nm.take_avoid(CH_AVOID);
				let cs: Vec<String> = (0..5)
					.map(|_| nm.take_avoid(CH_AVOID))
					.collect();
				let unpack = format!(
					"local {co}=({wi}-1)*5+1;local {c}=b[{sb}]({ws},{co},{co}+4);",
					co = nco, wi = nwi, c = cs.join(","), ws = nws, sb = prim_extra.0
				);
				let horn = format!(
					"(((({c1}-33)*94+{c2}-33)*94+{c3}-33)*94+{c4}-33)*94+{c5}-33",
					c1 = cs[0], c2 = cs[1], c3 = cs[2], c4 = cs[3], c5 = cs[4]
				);
				let unmask = if add_unmask {
					format!(
						"local {wd}=({h}+(4294967296-{kw}))%4294967296;{gc}={gc}+1;",
						wd = nwd, h = horn, kw = nkw, gc = ng
					)
				} else {
					format!(
						"local {wd}=({h}-{kw})%4294967296;{gc}={gc}+1;",
						wd = nwd, h = horn, kw = nkw, gc = ng
					)
				};
				format!(
					"{key}{unpack}{unmask}{mask}{emit}{wil}={wil}+1;",
					key = key_src, unpack = unpack, unmask = unmask, mask = mask_src,
					emit = byte_emit, wil = nwil
				)
			} else {
				let byte_at = |k: i64| {
					format!(
						"(b[{sb}]({ws},({wi}-1)*5+{k})-33)",
						ws = nws, wi = nwi, k = k, sb = prim_extra.0
					)
				};
				let vhorn = format!(
					"(((({b1})*94+{b2})*94+{b3})*94+{b4})*94+{b5}",
					b1 = byte_at(1),
					b2 = byte_at(2),
					b3 = byte_at(3),
					b4 = byte_at(4),
					b5 = byte_at(5)
				);
				let unmask = if add_unmask {
					format!(
						"local {wd}=(({vhorn}+(4294967296-{kw}))%4294967296);{gc}={gc}+1;",
						wd = nwd, vhorn = vhorn, kw = nkw, gc = ng
					)
				} else {
					format!(
						"local {wd}=(({vhorn}-{kw})%4294967296);{gc}={gc}+1;",
						wd = nwd, vhorn = vhorn, kw = nkw, gc = ng
					)
				};
				format!(
					"{key}{unmask}{mask}{emit}{wil}={wil}+1;",
					key = key_src, unmask = unmask, mask = mask_src,
					emit = byte_emit, wil = nwil
				)
			};
			let mut seg_code = String::new();
			let mut g = sw;
			while g <= ew {
let si = (g - 1) / BW_SLOT_WORDS;
let local_lo = (g - 1) % BW_SLOT_WORDS + 1;
				let slot_end_global = (si + 1) * BW_SLOT_WORDS;
				let seg_hi = ew.min(slot_end_global);
				let local_hi = local_lo + (seg_hi - g);
				// Each segment's slot/cursor locals live in their own
				// `do` block: segments per chunk grow with payload size
				// (fixed CHUNKS per carrier), and unscoped `local`s
				// would accumulate past Luau's 200-register limit in
				// the chunk leaf function.
				seg_code.push_str(&format!("do local {ws}=b[{slot}]; ", ws = nws, slot = bw_slots[si]));
				if while_words {
					seg_code.push_str(&format!(
						"local {wi}={lo};while {wi}<={hi} do {body}{wi}={wi}+1 end; ",
						wi = nwi, lo = local_lo, hi = local_hi, body = word_src
					));
				} else {
					seg_code.push_str(&format!(
						"for {wi}={lo},{hi} do {body}end; ",
						wi = nwi, lo = local_lo, hi = local_hi, body = word_src
					));
				}
				seg_code.push_str("end; ");
				g = seg_hi + 1;
			}
			let decoy_a = states[rng.int(0, (states.len() / 2) as i64) as usize];
			let decoy_b = states[rng.int((states.len() / 2) as i64, (states.len() - 1) as i64) as usize];
			let qc = nm.take_avoid(CH_AVOID);
			let qr = nm.take_avoid(CH_AVOID);
			let final_concat = if trim_style && divmod_bytes {
				format!(
					"b[{s_tc}]({t},nil,1,{blen})",
					s_tc = s_tcat, t = nt, blen = blen
				)
			} else if trim_style {
				format!(
					"(\"\")[(\"\")[\"char\"](115, 117, 98)](b[{s_tc}]({t},nil,1,{nw}),1,{blen})",
					s_tc = s_tcat, t = nt, nw = nw, blen = blen
				)
			} else {
				format!(
					"(\"\")[(\"\")[\"char\"](115, 117, 98)](b[{s_tc}]({t}),1,{blen})",
					s_tc = s_tcat, t = nt, blen = blen
				)
			};
			// Chunk chaining (chunk_idx > 1): feed a 28-bit polynomial
			// hash of the previous chunk's plaintext into the kg
			// feedback slot, mirroring the Rust-side keystream mix.
			// Chunk 1 keeps the initial ks_frag_b feedback untouched.
			let chunk_idx = k * CHUNKS + j + 1;
			let chain_src = if chunk_idx > 1 {
				let cp = nm.take_avoid(CH_AVOID);
				let ch = nm.take_avoid(CH_AVOID);
				let ci = nm.take_avoid(CH_AVOID);
				format!(
					"do local {cp}=C[{prev}];local {ch}=0;for {ci}=1,#{cp} do {ch}=({ch}*257+b[{sb}]({cp},{ci}))%268435456 end;b[{fb}]={ch} end; ",
					cp = cp,
					ch = ch,
					ci = ci,
					prev = chunk_idx - 1,
					sb = prim_extra.0,
					fb = kfrag[0]
				)
			} else {
				String::new()
			};
			let src = format!(
				"function(b,C,{ra},{rb},{rc},{rd},{re}) \
				 local {km}=(b[{kfa}]+b[{kfb}])%4294967296;local {kc}=(b[{kfc}]-b[{kfd}])%4294967296; \
				 local {bm}={km}%268435456;local {bc}={kc}%1048575;{bc}={bc}+1-{bc}%2; \
				 local {mw}=({m1e})%1048576;{mw}={mw}+1-{mw}%2;local {cw}={c2e}; \
				 local {t}={{}}; local {g}={sw}; \
				{chain}local {kv}=b[{kg}](b); local {wil}=1; local {ti}=1; \
				 {segs}\
				 {qc_src} {qr_src} \
				 C[{idx}]={final_concat}; \
				 return {ret},C,{rc},{rb},{rd},{re},{ra} end",
				idx = k * CHUNKS + j + 1,
				chain = chain_src,
				segs = seg_code,
				sw = sw,
				final_concat = final_concat,
				t = nt,
				g = ng,
				km = nkm,
				kc = nkc,
				bm = nbm,
				bc = nbc,
				mw = nmw,
				cw = ncw,
				m1e = kg_m1.as_str(),
				c2e = kg_c2.as_str(),
				kv = nkv,
				wil = nwil,
				ti = nti,
				kg = kg_slot,
				kfa = kfrag[1],
				kfb = kfrag[2],
				kfc = kfrag[3],
				kfd = kfrag[4],
				ret = ret,
				ra = ra,
				rb = rb,
				rc = rc,
				rd = rd,
				re = re,
				qc_src = idle_local(rng, &qc, &format!("C[{}]", k * CHUNKS + j + 1), decoy_a, decoy_b),
				qr_src = idle_local(rng, &qr, &format!("C[{}]", k * CHUNKS + j + 1), decoy_b, decoy_a),
			);
			fields.push(named(name.clone(), parse_expr(&src)));
			leaves.push((
				st,
				leaf(&name),
			));
		}
	}

	for fi in 0..filler {
		let (st, ret) = step(&mut state_i);
		let name = nm.take();
		let decoy_a = states[rng.int(0, (states.len() / 2) as i64) as usize];
		let decoy_b = states[rng.int((states.len() / 2) as i64, (states.len() - 1) as i64) as usize];
		let src = gen_filler_staging(
			fi,
			ret,
			&mut nm,
			rng,
			sumslot,
			auxslot,
			cap_slots,
			st_slots[0],
			decoy_a,
			decoy_b,
		);
		fields.push(named(name.clone(), parse_expr(&src)));
		leaves.push((
			st,
			leaf(&name),
		));
	}

	{
		fillers = (0..5).map(|_| nm.take_avoid(&["b", "C", "Q", "R", "d", "E", "i"])).collect();
		rng.shuffle(&mut fillers);
		let (ra, rb, rc, rd, re) = (fillers[0].as_str(), fillers[1].as_str(), fillers[2].as_str(), fillers[3].as_str(), fillers[4].as_str());
		let (st, ret) = step(&mut state_i);
		let src = format!(
			"function(b,C,{ra},{rb},{rc},{rd},{re}) {interp} \
			 C[{vmslot}]={vm}; return {ret},C,{rc},{rb},{rd},{re},{ra} end",
			interp = interp_src,
			vmslot = vmslot,
			vm = vm_name,
			ret = ret,
			ra = ra,
			rb = rb,
			rc = rc,
			rd = rd,
			re = re,
		);
		fields.push(slotted(runner1, parse_expr(&src)));
		leaves.push((
			st,
			format!("{lhs6}=b[{}](b,C,{sv},{rhs5});continue;", runner1),
		));
	}

	{
		fillers = (0..5).map(|_| nm.take_avoid(&["b", "C", "Q", "R", "d", "E", "i"])).collect();
		rng.shuffle(&mut fillers);
		let (ra, rb, rc, rd, re) = (fillers[0].as_str(), fillers[1].as_str(), fillers[2].as_str(), fillers[3].as_str(), fillers[4].as_str());
		let (st, ret) = step(&mut state_i);
		let cargs: Vec<String> = (0..n)
			.map(|k| {
				let base = k * CHUNKS + 1;
				(0..CHUNKS)
					.map(|j| format!("C[{}]", base + j))
					.collect::<Vec<_>>()
					.join("..")
			})
			.collect();
		let wrap_n: i64 = rng.int(4, 40);
		let vm_args = cargs.join(",");
		let src = format!(
			"function(b,C,{ra},{rb},{rc},{rd},{re}) \
			 local E=function(...) return C[{vmslot}]({vm_args}) end; \
			 C[{auxslot}],C[{entryslot}]={wrap_n},function(...) return b[{r2}](b,E,...) end; \
			 b.{ehandler}=C[{entryslot}]; \
			 return {ret},C,{rb},{rc},{rd},{re},{ra} end",
			vmslot = vmslot,
			vm_args = vm_args,
			auxslot = auxslot,
			entryslot = entryslot,
			wrap_n = wrap_n,
			r2 = runner2,
			ehandler = ehandler,
			ret = ret,
			ra = ra,
			rb = rb,
			rc = rc,
			rd = rd,
			re = re,
		);
		fields.push(named(ehandler.clone(), parse_expr(&src)));
		leaves.push((
			st,
			leaf(&ehandler),
		));
	}

	{
		fillers = (0..5).map(|_| nm.take_avoid(&["b", "C", "Q", "R", "d", "E", "i"])).collect();
		rng.shuffle(&mut fillers);
		let (ra, rb, rc, rd, re) = (fillers[0].as_str(), fillers[1].as_str(), fillers[2].as_str(), fillers[3].as_str(), fillers[4].as_str());
		let (st, ret) = step(&mut state_i);
		let mut body = String::from("local s=0;");
		const V1H_FORBID: &[&str] = &["C", "E", "i", "Q", "d", "eo"];
		let mut accs: Vec<String> = Vec::new();
		for _k in 0..n {
			accs.push(nm.take_avoid(V1H_FORBID));
		}
		for k in 0..n {
			let base = k * CHUNKS + 1;
			let acc = &accs[k];
			body.push_str(&format!("local {acc}=0;"));
			for j in 0..CHUNKS {
				let c = base + j;
				match (k + j) % 3 {
					0 => body.push_str(&format!(
						"for i=1,#C[{c}] do {acc}={acc}+b[{sb}](C[{c}],i) end;",
						c = c,
						acc = acc,
						sb = prim_extra.0,
					)),
					1 => body.push_str(&format!(
						"local i=1;while i<=#C[{c}] do {acc}={acc}+b[{sb}](C[{c}],i);i=i+1 end;",
						c = c,
						acc = acc,
						sb = prim_extra.0,
					)),
					_ => body.push_str(&format!(
						"for i=#C[{c}],1,-1 do {acc}={acc}+b[{sb}](C[{c}],i) end;",
						c = c,
						acc = acc,
						sb = prim_extra.0,
					)),
				}
			}
			let decoy_a = states[rng.int(0, (states.len() / 2) as i64) as usize];
			let decoy_b = states[rng.int((states.len() / 2) as i64, (states.len() - 1) as i64) as usize];
			let qv = nm.take_avoid(&["b", "C", "s", "E", "i", "Q"]);
			body.push_str(&format!(
				"{qv_src}s=b:{mod}(b:{mul}(s,31)+{acc}+{qv}-{qv});",
				mod = modulo,
				mul = mul,
				acc = acc,
				qv = qv,
				qv_src = idle_local(rng, &qv, "s", decoy_a, decoy_b),
			));
		}
		let src = format!(
			"function(b,C,{ra},{rb},{rc},{rd},{re}) {body} C[{verifyslot}]=s; \
			 return {ret},C,{rb},{rc},{re},{rd},{ra} end",
			body = body,
			verifyslot = verifyslot,
			ret = ret,
			ra = ra,
			rb = rb,
			rc = rc,
			rd = rd,
			re = re,
		);
		fields.push(named(v1h.clone(), parse_expr(&src)));
		leaves.push((
			st,
			leaf(&v1h),
		));
	}
	{
let (st, _ret) = step(&mut state_i);
		let v2n: Vec<String> = (0..5).map(|_| nm.take_avoid(&["b", "C"])).collect();
		let src = format!(
			"function(b,C,{n0},{n1},{n2},{n3},{n4}) if C[{verifyslot}]~=C[{sumslot}] then C[{sumslot}]=C[{sumslot}]+7919; C[{entryslot}]=nil; C[{vmslot}]=nil end; \
			 return {sdone},C,{n1},{n2},{n3},{n4},{n0} end",
			verifyslot = verifyslot,
			sumslot = sumslot,
			entryslot = entryslot,
			vmslot = vmslot,
			sdone = sdone,
			n0 = v2n[0],
			n1 = v2n[1],
			n2 = v2n[2],
			n3 = v2n[3],
			n4 = v2n[4],
		);
		fields.push(named(v2h.clone(), parse_expr(&src)));
		leaves.push((
			st,
			leaf(&v2h),
		));
	}

	fields.push(named(
		ctl.clone(),
		parse_expr(&format!(
			"function(b,C,{sv}) local h=if {sv}>={} then 2 else 1; \
			 if h==2 then return 2,C[{}] end; return 1 end",
			sdone, entryslot, sv = sv
		)),
	));

	{
		let wrapped: Vec<(i64, String)> = leaves
			.iter()
			.map(|(st, code)| {
				(
					*st,
					state_guard_wrap(*st, code.clone(), rng, &sv, sumslot, auxslot, sdone),
				)
			})
			.collect();
		let tree = dispatch_tree(&sv, &wrapped, 0, wrapped.len());
		// invariant: dispatch_tree always emits at least one leaf
		let max_leaf = leaves.last().unwrap().0;
		// Mod 5.2 prologue: runs exactly once, before any leaf (hence
		// before the first `b[kg](b)` draw). Mirrors the Layer-2
		// probe semantics: a really missing `debug` / `debug.info` /
		// `loadstring` (nil in both chunk env and getfenv(0)) falls back
		// to the "[C]" source; a present-but-wrong or non-nil non-function
		// probe, an exceptional debug.info call, or a non-"[C]" source
		// fails closed by leaving the keystream desynchronized.
		// The expected fold is the build-time `um_mul`/`um_init` hash of
		// the three "[C]" bytes (the measured hash-31 constant 89621 is
		// only the canonical constant; per-build values are randomized).
		// All names resolve through char codes on the "" anchor; no
		// readable library/member string enters the artifact.
		// Resolution anchor is the *real* global environment,
		// reached through `getfenv(0)` exactly like the Layer-2
		// shell probe (`GFE(0)`): under a `setfenv` sandbox the
		// chunk-visible `_G` is the sandbox clone, whose tampered
		// `loadstring`/`pcall` entries are the guard layer's
		// business to reject, not this layer's to consume. When
		// `getfenv` is absent or not a function (an explicitly
		// allowed environment), the probe falls back to `_G`.
		let env_probe = format!(
			"do local _ch=(\"\")[\"char\"] local _t=_G[_ch(116,121,112,101)] local _g0=_G local _gf=_G[_ch(103,101,116,102,101,110,118)] if _t(_gf)==_ch(102,117,110,99,116,105,111,110) then _g0=_gf(0) or _G end \
			 local _p=_g0[_ch(112,99,97,108,108)] local _dg=_g0[_ch(100,101,98,117,103)] local _ls=_g0[_ch(108,111,97,100,115,116,114,105,110,103)] \
			 local _fn_t=_ch(102,117,110,99,116,105,111,110) local _tb_t=_ch(116,97,98,108,101) local _sr=nil local _bad=false \
			 if _dg==nil then \
			  if _ls~=nil and _t(_ls)~=_fn_t then _bad=true else _sr=_ch(91,67,93) end \
			 elseif _t(_dg)~=_tb_t then _bad=true \
			 else local _inf=_dg[_ch(105,110,102,111)] \
			  if _inf==nil then if _ls~=nil and _t(_ls)~=_fn_t then _bad=true else _sr=_ch(91,67,93) end \
			  elseif _t(_inf)~=_fn_t then _bad=true \
			  elseif _ls==nil then _sr=_ch(91,67,93) \
			  elseif _t(_ls)~=_fn_t then _bad=true \
			  else local _ok,_res=_p(function() return _inf(_ls,_ch(115)) end) if _ok and _t(_res)==_ch(115,116,114,105,110,103) then _sr=_res else _bad=true end end end \
			 local _hh={ui} if (not _bad) and _sr~=nil then for _k=1,#_sr do _hh=(_hh*{um}+b[{sb}](_sr,_k))%268435456 end end b[{ks}]=(b[{ks}]+_hh)%268435456 end ",
			ui = um_init,
			um = um_mul,
			sb = prim_extra.0,
			ks = ks_slot,
		);
		let src = format!(
			"function(b,C,{lhs6}) {probe}while true do if {sv}<={} then {} \
			 elseif {sv}=={} then local h,E=b:{}(C,{sv}); if h==2 then return 2,E end; {sv}=h \
			 else local _ivz=false _ivz=_ivz[_ivz] end end end",
			max_leaf, tree, sdone, ctl, lhs6 = lhs6, sv = sv, probe = env_probe
		);
		fields.push(named(loop_name.clone(), parse_expr(&src)));
	}

	{
		let mid = states[(nsteps as usize) / 2];
		let src = format!(
			"function(b,C,{lhs6}) local K={{[7]='{}'}}; \
			 while true do if {sv}<={} then \
			 return b[K[7]](b,C,{sv},{rhs5}) else return b:{}(C,{sv},{rhs5}) end end end",
			loop_name, mid, loop_name, lhs6 = lhs6, sv = sv, rhs5 = rhs5
		);
		fields.push(named(xl.clone(), parse_expr(&src)));
	}

	{
		// Guard builds fail closed when the staged entry resolves to a
		// non-function (e.g. a tampered primitive silently corrupted the
		// bootstrap): without this, the chunk tail calls nil and the
		// corruption masquerades as an ordinary runtime error instead of
		// the guard's bounded boolean-index abort.
		let entry_check = if guard {
			"do local _ch=(\"\")[\"char\"] local _g0=_G local _gf=_G[_ch(103,101,116,102,101,110,118)] if _G[_ch(116,121,112,101)](_gf)==_ch(102,117,110,99,116,105,111,110) then _g0=_gf(0) or _G end if _g0[_ch(116,121,112,101)](B)~=_ch(102,117,110,99,116,105,111,110) then local _gf2=false _gf2=_gf2[_gf2] end end "
		} else {
			""
		};
		let src = format!(
			"function(b,...) local u,z,Z,o,w,K,G,q,M,F,H,E=b:{init}(); \
		 local {lhs6},C=z,Z,o,w,K,G,{{}}; C[{ss}]=0; C[{ax}]=0; \
		 do local u=1; local w=u+1-1; local o=w-u; if o~=0 then C[{ss}]=o end end; \
		 local J={{[4]='{xl}',[7]='{xl}'}}; \
		 while u do local h2,B=b[J[4]](b,C,{sv},{rhs5}); \
		if h2==2 then {entry_check}return B end end end",
			entry_check = entry_check,
			init = init,
			ss = sumslot,
			ax = auxslot,
			xl = xl,
			lhs6 = lhs6,
			sv = sv,
			rhs5 = rhs5,
		);
		fields.push(named(fc.clone(), parse_expr(&src)));
	}

	fields.push(slotted(
		runner2,
		parse_expr("function(b,E,...) return E(...) end"),
	));

	{
		let mk_arr = |vals: &Vec<i64>| Expr::Table {
			fields: vals
				.iter()
				.map(|&w| TableField::Array(Expr::Num { value: w as f64, isfloat: false }))
				.collect(),
		};
		fields.push(slotted(st_slots[0], mk_arr(&st1)));
		fields.push(slotted(st_slots[1], mk_arr(&st2)));
	}

	(fields, fc)
}

#[cfg(test)]
mod tests {
	use super::{
		bw_word_key, dispatch_tree, encode_chunk_words, idle_local, step_chunk_state, word_mask_4,
		BW_SLOT_WORDS,
	};

	const M28: i64 = 268_435_456;
	const M32: i64 = 4_294_967_296;

	/// Rust mirror of the Lua chunk decoder arithmetic: every division uses
	/// `(x - x % D) / D` because the chunk leaf never binds `math.floor`.
	fn lua_word_mask_4(state: i64) -> [u8; 4] {
		let s = state.rem_euclid(M28);
		let mut x = (s + (s % 16_384) * ((s - s % 16_384) / 16_384)) % M28;
		x = (x * 257 + (x - x % 65_536) / 65_536) % M28;
		let b0 = x % 256;
		let b1 = ((x - x % 256) / 256) % 256;
		let b2 = ((x - x % 65_536) / 65_536) % 256;
		let hi = (x - x % 16_777_216) / 16_777_216;
		let b3 = (hi ^ (((x % 256) * 3) % 256)) % 256;
		[b0 as u8, b1 as u8, b2 as u8, b3 as u8]
	}

	/// Rust mirror of the Lua BW mask-key arithmetic.
	fn lua_bw_word_key(bm0: i64, bc0: i64, g: i64) -> i64 {
		let bm = bm0.rem_euclid(M32) % M28;
		let mut bc = bc0.rem_euclid(M32) % 1_048_575;
		// Lua has no `| 1`; `x + 1 - x % 2` is identical for integers.
		bc = bc + 1 - bc % 2;
		let gm = g.rem_euclid(65_536);
		let mut ky =
			(bm + g * bc + ((gm * gm) % 65_536) * 257) % M28;
		ky = (ky + (ky % 16_384) * ((ky - ky % 16_384) / 16_384)) % M28;
		ky = (ky * 257 + (ky - ky % 65_536) / 65_536) % M28;
		let lo = ky % 65_536;
		let hi = (ky - ky % 65_536) / 65_536;
		(ky * 65_536 + ((lo * 257 + hi * 3) % 65_536)) % M32
	}

	#[test]
	fn dispatch_tree_leaves_require_exact_state() {
		let leaves: Vec<(i64, String)> = vec![
			(10, "STEP_A;".to_string()),
			(25, "STEP_B;".to_string()),
			(40, "STEP_C;".to_string()),
		];
		let tree = dispatch_tree("sv", &leaves, 0, leaves.len());
		for st in [10, 25, 40] {
			assert!(tree.contains(&format!("if sv=={st} then")), "{tree}");
		}
		assert_eq!(tree.matches("_ivz=_ivz[_ivz]").count(), 3, "{tree}");
	}

	#[test]
	fn idle_local_never_shadows_target_when_name_is_underscore_t() {
		for seed in 1u64..=128 {
			let mut rng = crate::rng::Rng::new(seed);
			let src = idle_local(&mut rng, "_t", "s", 83, 184);
			assert!(
				!src.contains("local _t;do local _t="),
				"seed {seed} shadowed target local _t: {src}"
			);
		}
	}

	#[test]
	fn step_chunk_state_and_word_mask_4_boundary_vectors() {
		// Pinned vectors at the 28-bit state boundaries.
		assert_eq!(step_chunk_state(0, 1_048_575, 268_000_001, 1), 268_000_018);
		assert_eq!(step_chunk_state(268_435_455, 1_048_575, 268_000_001, 1), 266_951_443);
		assert_eq!(step_chunk_state(268_435_455, 1, 0, 100), 1_699);
		assert_eq!(step_chunk_state(123_456_789, 524_301, 182_347_953, 1), 53_465_811);
		assert_eq!(step_chunk_state(0, 1, 0, 1), 17);
		assert_eq!(word_mask_4(0), [0, 0, 0, 0]);
		assert_eq!(word_mask_4(1), [1, 1, 0, 3]);
		assert_eq!(word_mask_4(16_384), [0, 64, 64, 0]);
		assert_eq!(word_mask_4(268_435_455), [255, 143, 127, 242]);
		assert_eq!(word_mask_4(123_456_789), [12, 19, 183, 33]);

		// Boundary states x word_idx 1..=100: Rust helpers stay in range,
		// match the Lua arithmetic mirror bit-for-bit, and never repeat a
		// mask for consecutive words.
		let mut prev = None;
		for &state in &[0i64, 268_435_455i64] {
			for wi in 1..=100i64 {
				let next = step_chunk_state(state, 1_048_575, 268_000_001, wi);
				assert!((0..M28).contains(&next), "state out of range: {next}");
				assert_eq!(next, (1_048_575i64 * state + 268_000_001 + wi * 17) % M28);
				let st = step_chunk_state(123_456_789, 524_301, 182_347_953, wi);
				let m = word_mask_4(st);
				assert_eq!(m, lua_word_mask_4(st), "Lua mirror mismatch at wi={wi}");
				if let Some(p) = prev {
					assert_ne!(p, m, "word mask repeated at wi={wi}");
				}
				prev = Some(m);
			}
		}

		// BW mask key stays < 2^32 and matches the Lua mirror over 100 words.
		let (bm0, bc0) = (0x9E37_79B9i64, 0x85EB_CA6Bi64 | 1);
		for g in 1..=100i64 {
			let k = bw_word_key(bm0, bc0, g);
			assert!((0..M32).contains(&k));
			assert_eq!(k, lua_bw_word_key(bm0, bc0, g), "BW key mismatch at g={g}");
		}
	}

	#[test]
	fn chunk_decode_roundtrip_across_bw_slot_words_boundary() {
		const PLAIN_LEN: usize = 760;
		let plain: Vec<u8> = (0..PLAIN_LEN)
			.map(|i| ((i * 73 + i / 3 + 5) & 0xFF) as u8)
			.collect();
		let (ks_const, km_w, kc_w) = (123_456_789i64, 524_301i64, 12_345_679i64);
		let encoded = encode_chunk_words(&plain, ks_const, km_w, kc_w);
		assert_eq!(encoded.len(), PLAIN_LEN);
		let nw = encoded.len().div_ceil(4);
		let mut padded = encoded.clone();
		while padded.len() % 4 != 0 {
			padded.push(0);
		}
		let mut chunk_words: Vec<u32> = Vec::with_capacity(nw);
		for w4 in padded.chunks(4) {
			chunk_words.push(u32::from_le_bytes([w4[0], w4[1], w4[2], w4[3]]));
		}

		// Place the chunk so it starts near the end of a BW slot and crosses
		// two slot boundaries (prefix words 1..=85 -> chunk starts at word 86).
		let prefix_words = 85usize;
		let start_word = prefix_words + 1;
		let end_word = start_word + nw - 1;
		assert!(start_word <= BW_SLOT_WORDS, "chunk must start inside slot 0");
		assert!(
			end_word > 2 * BW_SLOT_WORDS,
			"chunk must cross at least two BW_SLOT_WORDS boundaries"
		);
		let mut all_raw: Vec<u32> = vec![0xDEAD_BEEF; prefix_words];
		all_raw.extend_from_slice(&chunk_words);
		let (bm0, bc0) = (0x9E37_79B9i64, 0x85EB_CA6Bi64 | 1);
		let masked: Vec<u32> = all_raw
			.iter()
			.enumerate()
			.map(|(gi, &w)| {
				let key = bw_word_key(bm0, bc0, gi as i64 + 1);
				((w as i64 + key) % M32) as u32
			})
			.collect();

		let decode = |reset_wil_per_segment: bool| -> Vec<u8> {
			let mut decoded: Vec<u8> = Vec::new();
			let mut wstate = ks_const;
			// Trap 4: chunk-local word index lives OUTSIDE the segment loop.
			let mut chunk_wil = 1i64;
			let mut g = start_word;
			while g <= end_word {
				let si = (g - 1) / BW_SLOT_WORDS;
				let local_lo = (g - 1) % BW_SLOT_WORDS + 1;
				let seg_hi = end_word.min((si + 1) * BW_SLOT_WORDS);
				let local_hi = local_lo + (seg_hi - g);
				let mut wi_local = if reset_wil_per_segment { 1i64 } else { chunk_wil };
				for local in local_lo..=local_hi {
					let gi = si * BW_SLOT_WORDS + local; // 1-based global word
					let h = masked[gi - 1] as i64;
					let key = lua_bw_word_key(bm0, bc0, gi as i64);
					let wd = (h - key).rem_euclid(M32); // Lua `%` on negative -> positive
					wstate = step_chunk_state(wstate, km_w, kc_w, wi_local);
					let m4 = lua_word_mask_4(wstate);
					let mut x = wd;
					for bi in 0..4 {
						let byte = (x % 256) as u8;
						decoded.push(byte ^ m4[bi]);
						x = (x - x % 256) / 256;
					}
					wi_local += 1;
					if !reset_wil_per_segment {
						chunk_wil += 1;
					}
				}
				g = seg_hi + 1;
			}
			decoded.truncate(PLAIN_LEN);
			decoded
		};

		assert_eq!(decode(false), plain);
		// Sanity: resetting the word index per segment (the forbidden bug)
		// desynchronizes the mask and must NOT recover the plaintext.
		assert_ne!(decode(true), plain);
	}

	#[test]
	fn single_byte_ramp_xor_bruteforce_cannot_recover_long_chunk() {
		let plain = b"local function f(a,b) return a*b+42 end -- phase31";
		assert!(plain.len() > 16);
		let encoded = encode_chunk_words(plain, 98_765_432, 524_301, 12_345_679);
		assert_eq!(encoded.len(), plain.len());

		// The effective per-byte mask is not a `(k + i + 1) % 256` ramp.
		let eff: Vec<u8> = plain
			.iter()
			.zip(encoded.iter())
			.map(|(&p, &c)| p ^ c)
			.collect();
		assert!(eff.windows(2).any(|w| w[1] != w[0].wrapping_add(1)));

		let mut best_matches = 0usize;
		for k in 0..=255usize {
			let mut matches = 0usize;
			for (i, &c) in encoded.iter().enumerate() {
				let key = (k + i + 1) % 256;
				if (c ^ (key as u8)) == plain[i] {
					matches += 1;
				}
			}
			assert!(matches < plain.len(), "key {k} recovered the whole chunk");
			best_matches = best_matches.max(matches);
		}
		// Across all 256 ramp keys, only a handful of bytes can coincide by
		// chance; the old single-byte kf scheme recovered 100% for one key.
		assert!(
			best_matches <= 8,
			"ramp brute force recovered too many bytes: {best_matches}/{}",
			plain.len()
		);
	}
}
