use crate::anti;
use crate::ast::{Block, Expr, Stmt, TableField};
use crate::mangle;
use crate::parser;
use crate::printer;
use crate::rng::Rng;
use crate::symtab;

const GUARD_PREAMBLE: &str = r###"local _guard = (function()
	local function abort()
		local al = 0
		local az = 1
		local zm = 65536
		while al < zm do
			al = al + 1
			az = (az * 80659 + 95050511 + al) % 268435456
		end
		local zf = false
		zf = zf[zf]
		local zn
		return zn[az]
	end

	local _raw_type = type
	local _raw_pcall = pcall
	if _raw_type(_raw_type) ~= "function" or _raw_type(_raw_pcall) ~= "function" then
		abort()
	end
	if _raw_type(nil) ~= "nil" or _raw_type(0) ~= "number" or _raw_type("A") ~= "string" or _raw_type(true) ~= "boolean" or _raw_type({}) ~= "table" then
		abort()
	end
	local _ok_err = _raw_pcall(_raw_type)
	if _ok_err then
		abort()
	end
	local _ok_ok, _ok_v = _raw_pcall(_raw_type, 0)
	if not _ok_ok or _ok_v ~= "number" then
		abort()
	end

	-- Bootstrap env (plaintext-surface repair): `getfenv`/`_G`/`type`/
	-- `pcall` are the guard's documented bootstrap anchors. Every other
	-- host name is resolved through this env table with sealed keys, so
	-- no bare API identifier is needed as a pick() fallback.
	local _genv
	if getfenv then
		local _okg, _g0 = _raw_pcall(getfenv, 0)
		if _okg and _raw_type(_g0) == "table" then
			_genv = _g0
		end
	end
	if _raw_type(_genv) ~= "table" then
		_genv = _G
	end

	local function pick(k, fb)
		if _raw_type(EV) == "table" then
			local ok, v = _raw_pcall(function()
				return EV[k]
			end)
			if not ok then
				return false
			end
			if v ~= nil then
				return v
			end
		end
		if _raw_type(_G) == "table" then
			local ok, v = _raw_pcall(function()
				return _G[k]
			end)
			if not ok then
				return false
			end
			if v ~= nil then
				return v
			end
		end
		if _raw_type(_genv) == "table" then
			local ok, v = _raw_pcall(function()
				return _genv[k]
			end)
			if not ok then
				return false
			end
			if v ~= nil then
				return v
			end
		end
		return fb
	end

	local type = pick("type", nil)
	local pcall = pick("pcall", nil)
	local xpcall = pick("xpcall", nil)
	local error = pick("error", nil)
	local rawget = pick("rawget", nil)
	local rawset = pick("rawset", nil)
	local getmetatable = pick("getmetatable", nil)
	local setmetatable = pick("setmetatable", nil)
	local tostring = pick("tostring", nil)
	local tonumber = pick("tonumber", nil)
	local selectFn = pick("select", nil)
	local print = pick("print", nil)
	local warn = pick("warn", nil)
	local newproxy = pick("newproxy", nil)
	local nextFn = pick("next", NXT)
	local osTable = pick("os", nil)
	local dbgTable = pick("debug", nil)
	local debugInfo
	if _raw_type(dbgTable) == "table" then
		local okd, di = _raw_pcall(function()
			return dbgTable["info"]
		end)
		if okd then
			debugInfo = di
		else
			debugInfo = false
		end
	end
	local unpackFn = pick("unpack", nil)
	local tblTable = pick("table", nil)
	local tableUnpackFn
	if _raw_type(tblTable) == "table" then
		local oku, tu = _raw_pcall(function()
			return tblTable["unpack"]
		end)
		if oku then
			tableUnpackFn = tu
		else
			tableUnpackFn = false
		end
	end

	local failed = false

	local function tripwire()
		failed = true
		abort()
	end

	local canaries = {}

	local env

"###;

const GUARD_EPILOGUE: &str = r###"
	if failed then
		abort()
	end

	return canaries
end)()"###;

fn assemble_guard(rng: &mut Rng) -> String {
	let mut order: Vec<usize> = (0..anti::STAGES.len()).collect();
	rng.shuffle(&mut order);
	let env_pos = order.iter().position(|&idx| anti::STAGES[idx].0 == "env");
	let misc_pos = order.iter().position(|&idx| anti::STAGES[idx].0 == "misc");
	if let (Some(ep), Some(mp)) = (env_pos, misc_pos) {
		if mp < ep {
			order.swap(mp, ep);
		}
	}
	let mut src = String::from(GUARD_PREAMBLE);
	for &i in &order {
		src.push_str(anti::STAGES[i].1);
		src.push('\n');
	}
	src.push('\n');
	for &i in &order {
		src.push('\t');
		src.push_str(anti::STAGES[i].2);
		src.push('\n');
	}
	src.push_str(GUARD_EPILOGUE);
	src
}


/// Build a `CHAR(b1, b2, ...)` call AST node for a raw byte string.
fn char_call(bytes: &[u8]) -> Expr {
	let args = bytes
		.iter()
		.map(|&b| Expr::Num {
			value: b as f64,
			isfloat: false,
		})
		.collect();
	Expr::Call {
		func: Box::new(Expr::Ident {
			name: "CHAR".to_string(),
			sym: None,
		}),
		args,
	}
}

/// Rewrite every string literal and field access in the guard AST to sealed
/// `CHAR(...)` expressions. Done on the AST so literal contents (including
/// strings that merely contain defense keywords as substrings) can never be
/// clobbered by text substitution; identifiers such as `_raw_type`, `getfenv`,
/// `_G`, `EV` and `NXT` are left untouched.
fn seal_expr(e: &mut Expr) {
	match e {
		Expr::Str { bytes, .. } | Expr::LongStr { bytes } => {
			*e = char_call(bytes);
		}
		Expr::Paren { e } => seal_expr(e),
		Expr::Dot { obj, name } => {
			seal_expr(obj);
			let name_bytes = name.as_bytes().to_vec();
			let obj = std::mem::replace(
				obj,
				Box::new(Expr::Nil),
			);
			*e = Expr::Index {
				obj,
				idx: Box::new(char_call(&name_bytes)),
			};
		}
		Expr::Index { obj, idx } => {
			seal_expr(obj);
			seal_expr(idx);
		}
		Expr::Call { func, args } => {
			seal_expr(func);
			for a in args.iter_mut() {
				seal_expr(a);
			}
		}
		Expr::Method { obj, args, .. } => {
			seal_expr(obj);
			for a in args.iter_mut() {
				seal_expr(a);
			}
		}
		Expr::Un { e, .. } => seal_expr(e),
		Expr::Bin { l, r, .. } => {
			seal_expr(l);
			seal_expr(r);
		}
		Expr::IfExpr { arms, elseb } => {
			for (c, v) in arms.iter_mut() {
				seal_expr(c);
				seal_expr(v);
			}
			seal_expr(elseb);
		}
		Expr::Table { fields } => {
			for f in fields.iter_mut() {
				match f {
					TableField::Array(v) => seal_expr(v),
					TableField::Key { key, value } => {
						seal_expr(key);
						seal_expr(value);
					}
				}
			}
		}
		Expr::Function { body, .. } => seal_block(body),
		Expr::Num { .. }
		| Expr::SealedStr { .. }
		| Expr::Bool { .. }
		| Expr::Nil
		| Expr::Vararg
		| Expr::Ident { .. } => {}
	}
}

fn seal_block(block: &mut Block) {
	for stmt in block.stmts.iter_mut() {
		match stmt {
			Stmt::Local { values, .. } => {
				for v in values.iter_mut() {
					if let Some(e) = v {
						seal_expr(e);
					}
				}
			}
			Stmt::LocalFunc { func, .. } => seal_block(&mut func.body),
			Stmt::FuncDecl { obj, func, .. } => {
				if let Some(o) = obj {
					seal_expr(o);
				}
				seal_block(&mut func.body);
			}
			Stmt::Assign { targets, values } => {
				for t in targets.iter_mut() {
					seal_expr(t);
				}
				for v in values.iter_mut() {
					seal_expr(v);
				}
			}
			Stmt::ExprStmt(e) => seal_expr(e),
			Stmt::If { cond, thenb, elsifs, elseb } => {
				seal_expr(cond);
				seal_block(thenb);
				for (c, b) in elsifs.iter_mut() {
					seal_expr(c);
					seal_block(b);
				}
				if let Some(b) = elseb {
					seal_block(b);
				}
			}
			Stmt::While { cond, body } => {
				seal_expr(cond);
				seal_block(body);
			}
			Stmt::Repeat { body, cond } => {
				seal_block(body);
				seal_expr(cond);
			}
			Stmt::ForNum { start, limit, step, body, .. } => {
				seal_expr(start);
				seal_expr(limit);
				if let Some(s) = step {
					seal_expr(s);
				}
				seal_block(body);
			}
			Stmt::ForGen { iters, body, .. } => {
				for it in iters.iter_mut() {
					seal_expr(it);
				}
				seal_block(body);
			}
			Stmt::Do(b) => seal_block(b),
			Stmt::Return(es) => {
				for e in es.iter_mut() {
					seal_expr(e);
				}
			}
			Stmt::Break | Stmt::Continue => {}
		}
	}
}

fn seal_guard_block(src: &str) -> Option<Block> {
	let mut block = parser::parse(src, true).ok()?;
	seal_block(&mut block);
	Some(block)
}

/// AST-based sealing for tests and callers that want the printed guard text.
#[allow(dead_code)]
fn seal_guard_text(src: &str) -> String {
	match seal_guard_block(src) {
		Some(mut block) => {
			let table = symtab::resolve(&mut block);
			printer::print_chunk_luau(&table, &block)
		}
		None => src.to_string(),
	}
}

pub fn hboot_guard_source(rng: &mut Rng) -> (String, String) {
	let assembled = assemble_guard(rng);
	let mangled = match seal_guard_block(&assembled) {
		Some(mut block) => {
			let mut table = symtab::resolve(&mut block);
			mangle::mangle(&mut table, rng);
			printer::print_chunk_luau(&table, &block)
		}
		None => assembled,
	};
	let trimmed = mangled.trim_start();
	let holder = trimmed
		.strip_prefix("local ")
		.and_then(|r| r.split('=').next())
		.map(|s| s.trim().to_string())
		.unwrap_or_else(|| "_hp".to_string());
	(mangled, holder)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn hboot_guard_parses_and_leaves_no_plaintext_defense_words() {
		let mut rng = Rng::new(42);
		let (src, holder) = hboot_guard_source(&mut rng);
		assert!(!holder.is_empty());
		assert!(
			parser::parse(&src, true).is_ok(),
			"hboot_guard_source must produce valid Luau"
		);
		assert!(
			!src.contains('"'),
			"unhidden string literal leaked in hboot_guard_source: {}",
			src
		);
		for word in [
			"\"newproxy\"",
			"\"__tostring\"",
			"\"__metatable\"",
			"\"loadstring\"",
			"\"xpcall\"",
			"\"debug\"",
		] {
			assert!(
				!src.contains(word),
				"plaintext defense literal leaked in hboot_guard_source: {}",
				word
			);
		}
	}

	fn char_bytes(e: &Expr) -> Option<Vec<u8>> {
		match e {
			Expr::Call { func, args } => match &**func {
				Expr::Ident { name, .. } if name == "CHAR" => {
					let mut out = Vec::new();
					for a in args {
						match a {
							Expr::Num { value, .. } => out.push(*value as u8),
							_ => return None,
						}
					}
					Some(out)
				}
				_ => None,
			},
			_ => None,
		}
	}

	#[test]
	fn seal_guard_text_preserves_arbitrary_string_literals() {
		let src = "local x = \"foo_s_bar\"\nlocal y = \"a\\\"b\"\nlocal z = \"function\"";
		let sealed = seal_guard_text(src);
		assert!(
			parser::parse(&sealed, true).is_ok(),
			"sealed guard text must parse"
		);
		assert!(
			!sealed.contains('"'),
			"all string literals must be sealed: {}",
			sealed
		);
		let mut block = parser::parse(&sealed, true).unwrap();
		let _ = symtab::resolve(&mut block);
		let locals: Vec<&Stmt> = block.stmts.iter().collect();
		let mut got: Vec<Vec<u8>> = Vec::new();
		for st in locals {
			if let Stmt::Local { values, .. } = st {
				for v in values.iter().flatten() {
					got.push(char_bytes(v).expect("local value must be a CHAR call"));
				}
			}
		}
		assert_eq!(got, vec![b"foo_s_bar".to_vec(), b"a\"b".to_vec(), b"function".to_vec()]);
	}

	#[test]
	fn seal_guard_rewrites_dot_fields_and_metamethod_table_keys() {
		let src = "local _raw_type = getfenv\nlocal t = { __tostring = 1, __metatable = 2 }\nt.__index = 3\nlocal v = t.foo\nreturn EV, _G, NXT";
		let sealed = seal_guard_text(src);
		assert!(parser::parse(&sealed, true).is_ok());
		assert!(!sealed.contains('"'), "no string literals remain: {}", sealed);
		assert!(
			!sealed.contains(".__"),
			"metamethod dot access must be sealed: {}",
			sealed
		);
		for ident in ["_raw_type", "getfenv", "_G", "EV", "NXT"] {
			assert!(
				sealed.contains(ident),
				"identifier {} must be preserved verbatim: {}",
				ident,
				sealed
			);
		}
		let mut block = parser::parse(&sealed, true).unwrap();
		let _ = symtab::resolve(&mut block);
		let mut keys: Vec<Vec<u8>> = Vec::new();
		let mut dot_keys: Vec<Vec<u8>> = Vec::new();
		for st in block.stmts.iter() {
			match st {
				Stmt::Local { values, .. } => {
					for v in values.iter().flatten() {
						if let Expr::Table { fields } = v {
							for f in fields {
								if let TableField::Key { key, .. } = f {
									keys.push(
										char_bytes(key).expect("table key must be CHAR call"),
									);
								}
							}
						}
						if let Expr::Index { idx, .. } = v {
							dot_keys.push(char_bytes(idx).expect("field index must be CHAR call"));
						}
					}
				}
				Stmt::Assign { targets, .. } => {
					for t in targets {
						if let Expr::Index { idx, .. } = t {
							dot_keys.push(char_bytes(idx).expect("assign target must be CHAR call"));
						}
					}
				}
				_ => {}
			}
		}
		assert_eq!(keys, vec![b"__tostring".to_vec(), b"__metatable".to_vec()]);
		assert_eq!(dot_keys, vec![b"__index".to_vec(), b"foo".to_vec()]);
	}

}
