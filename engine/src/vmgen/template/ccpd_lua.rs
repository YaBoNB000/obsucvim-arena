/// CCPD Luau mirrors of `runtime_mask` (plan sections 5/9), bit-exact
/// and float-safe; kept in one place so the pinned-vector test can
/// extract and execute them verbatim.
pub(super) const CCPD_HELPERS_LUA: &str = r#"local function CCPDMUL(s, m)
  local s1 = s % 16384
  local s2 = (s - s1) / 16384
  return (s1 * m + ((s2 * m) % 16384) * 16384) % 268435456
end

local function CCPDAV(s)
  s = (s + 238516665) % 268435456
  local s1 = s % 16384
  local s2 = (s - s1) / 16384
  s = (s1 * 1540483477 + ((s2 * 1540483477) % 16384) * 16384) % 268435456
  s = (s + FLOOR(s / 8192) * 40503) % 268435456
  local t1 = s % 16384
  local t2 = (s - t1) / 16384
  return (t1 * 2246822507 + ((t2 * 2246822507) % 16384) * 16384) % 268435456
end

local function CCPDM(nonce, proto, block, lane, epoch)
  local s = nonce % 268435456
  s = (s * 31 + proto) % 268435456
  s = (s * 31 + block) % 268435456
  s = (s * 31 + lane) % 268435456
  s = (s * 961 + epoch) % 268435456
  return CCPDAV(s)
end

local function CCPDV(fctx, edge, block, visit, salt)
  local s = salt % 268435456
  s = (s * 31 + fctx % 268435456) % 268435456
  s = (s * 31 + edge % 268435456) % 268435456
  s = (s * 31 + block % 268435456) % 268435456
  s = (s * 31 + visit % 268435456) % 268435456
  return CCPDAV(s) % 4
end

local function CCPDR(salt, proto)
  local s = salt % 268435456
  s = (s * 31 + proto % 268435456) % 268435456
  s = (s * 31) % 268435456
  return CCPDAV(s)
end

local function CCPDO(fctx, edge, block, proto, site, ord, child, salt)
  local s = salt % 268435456
  s = (s * 31 + fctx % 268435456) % 268435456
  s = (s * 31 + edge % 268435456) % 268435456
  s = (s * 31 + block % 268435456) % 268435456
  s = (s * 31 + proto % 268435456) % 268435456
  s = (s * 31 + site % 268435456) % 268435456
  s = (s * 31 + ord % 268435456) % 268435456
  s = (s * 31 + child % 268435456) % 268435456
  s = (s * 31 + 7) % 268435456
  return CCPDAV(s)
end

local function CCPDI(org, ord, child, salt)
  local s = salt % 268435456
  s = (s * 31 + org % 268435456) % 268435456
  s = (s * 31 + ord % 268435456) % 268435456
  s = (s * 31 + child % 268435456) % 268435456
  return CCPDAV(s)
end

local _CCPD_PM = {
  [0] = {0, 1, 2, 3},
  [1] = {0, 1, 3, 2},
  [2] = {0, 2, 1, 3},
  [3] = {0, 2, 3, 1},
  [4] = {0, 3, 1, 2},
  [5] = {0, 3, 2, 1},
  [6] = {1, 0, 2, 3},
  [7] = {1, 0, 3, 2},
  [8] = {1, 2, 0, 3},
  [9] = {1, 2, 3, 0},
  [10] = {1, 3, 0, 2},
  [11] = {1, 3, 2, 0},
  [12] = {2, 0, 1, 3},
  [13] = {2, 0, 3, 1},
  [14] = {2, 1, 0, 3},
  [15] = {2, 1, 3, 0},
  [16] = {2, 3, 0, 1},
  [17] = {2, 3, 1, 0},
  [18] = {3, 0, 1, 2},
  [19] = {3, 0, 2, 1},
  [20] = {3, 1, 0, 2},
  [21] = {3, 1, 2, 0},
  [22] = {3, 2, 0, 1},
  [23] = {3, 2, 1, 0}
}

local function CCPDPM(code)
  return _CCPD_PM[code % 24]
end

local function CCPDCORG(E, site, ord, child)
  return CCPDO(E.fctx, E.cedge, E.bid, E.pfi, site, ord, child, E.bt.csa)
end
"#;

/// CCPD block decoder (plan Phase F), textually parallel to the legacy
/// bdec contract: masked window tables, bp/be/br, cache remask.
pub(super) const CCPD_BDEC_LUA: &str = r#"local function bdec(E, bi)
  E.ka = 0
  local pf = E.bt
  local fi = ((pf.sx - PM - 1) % 65521) + 1
  E.er = E.er + 1
  local wm = (E.er * WM + bi * WB + fi) % 65536
  local visit = (E.bv[bi] or 0) + 1
  E.bv[bi] = visit
  local edge = E.edge
  E.cedge = edge
  E.bid = bi
  local var = CCPDV(E.fctx, edge, bi - 1, visit, pf.csa)
  E.ka = (var * 173 + (bi - 1) * 37) % 65536
  E.kst = (var == 0 and 41) or (var == 1 and 73) or (var == 2 and 109) or 151
  local ck = (bi * pf.cd.ne + edge) * 4 + var
  local c = E.bch[ck]
  if c then
    local om = c[8]
    for wx = 1, #c[1] do
      c[1][wx] = (c[1][wx] - om + wm) % 256
      c[2][wx] = (c[2][wx] - om + wm) % 65536
      c[3][wx] = (c[3][wx] - om + wm) % 65536
      c[4][wx] = (c[4][wx] - om + wm) % 65536
      c[5][wx] = (c[5][wx] - om + wm) % 65536
    end
    c[8] = wm
    E.ww, E.w0, E.w1, E.w2, E.w3 = c[1], c[2], c[3], c[4], c[5]
    E.bp, E.be = c[6], c[7]
    E.br = wm
    return
  end
  local u0, u1, u2, u3, u4, nc
  if BC == 0 then
    if E.ww then
      u0, u1, u2, u3, u4 = E.ww, E.w0, E.w1, E.w2, E.w3
      for wx = 1, #u0 do u0[wx] = nil end
      for wx = 1, #u1 do u1[wx] = nil end
      for wx = 1, #u2 do u2[wx] = nil end
      for wx = 1, #u3 do u3[wx] = nil end
      for wx = 1, #u4 do u4[wx] = nil end
    else
      u0, u1, u2, u3, u4 = {}, {}, {}, {}, {}
    end
  elseif #E.bq >= BC then
    local oid = E.bq[1]
    for qx = 1, #E.bq - 1 do
      E.bq[qx] = E.bq[qx + 1]
    end
    E.bq[#E.bq] = nil
    local oc = E.bch[oid]
    E.bch[oid] = nil
    if oc then
      nc = oc
      u0, u1, u2, u3, u4 = oc[1], oc[2], oc[3], oc[4], oc[5]
      for wx = 1, #u0 do u0[wx] = nil end
      for wx = 1, #u1 do u1[wx] = nil end
      for wx = 1, #u2 do u2[wx] = nil end
      for wx = 1, #u3 do u3[wx] = nil end
      for wx = 1, #u4 do u4[wx] = nil end
    else
      u0, u1, u2, u3, u4 = {}, {}, {}, {}, {}
    end
  else
    u0, u1, u2, u3, u4 = {}, {}, {}, {}, {}
  end
  local blk = pf.cd.blocks[bi]
  if blk.inc[edge] == nil then E[16](0, 0) end
  local vd2 = blk.vs[var + 1]
  local bk = pf.bk
  local l = blk.ep - blk.sp + 1
  local base = vd2.po
  local limit = base + vd2.pl
  if limit > #bk then E[16](0, 0) end
  if vd2.pl < 5 * l then E[16](0, 0) end
  local pos = base
  local pm = CCPDPM(vd2.pc)
  local proto = fi - 1
  local bidx = bi - 1
  local ep = (vd2.pe + MZD) % 268435456
  local mb31 = (((((vd2.ms % 268435456) * 31 + proto) % 268435456) * 31 + bidx) % 268435456) * 31 % 268435456
  for i = 1, l do
    pos = pos + 1
    if pos > limit then E[16](0, 0) end
    local k = CCPDAV(((mb31 * 961 + ep) % 268435456))
    u0[i] = (bk[pos] - k % 256) % 256
    ep = (ep + vd2.mt) % 268435456
  end
  for j = 1, 4 do
    local col
    local pj = pm[j]
    if pj == 0 then col = u1 elseif pj == 1 then col = u2 elseif pj == 2 then col = u3 else col = u4 end
    ep = (vd2.pe + MZD) % 268435456
    local basej = (mb31 + j) % 268435456
    for i = 1, l do
      pos = pos + 1
      if pos > limit then E[16](0, 0) end
      local b1 = bk[pos]
      local v
      if b1 < 128 then
        v = b1
      else
        pos = pos + 1
        if pos > limit then E[16](0, 0) end
        local b2 = bk[pos]
        if b2 < 128 then
          v = (b1 - 128) + b2 * 128
        else
          pos = pos + 1
          if pos > limit then E[16](0, 0) end
          local b3 = bk[pos]
          if b3 < 128 then
            v = (b1 - 128) + (b2 - 128) * 128 + b3 * 16384
          else
            pos = pos + 1
            if pos > limit then E[16](0, 0) end
            local b4 = bk[pos]
            v = (b1 - 128) + (b2 - 128) * 128 + (b3 - 128) * 16384 + b4 * 2097152
          end
        end
      end
      local k = CCPDAV(((basej * 961 + ep) % 268435456))
      col[i] = (v - k % 65536) % 65536
      ep = (ep + vd2.mt) % 268435456
    end
  end
  if pos ~= limit then E[16](0, 0) end
  local clos = pf.cd.clos
  for i = 1, l do
    if u0[i] == clos then u2[i] = u2[i] + 1 end
  end
  local kb = (CCPDM(vd2.ms, proto, bidx, 5, vd2.pe) % 65520) + 1
  local lk, gg, sg, ls = pf.cd.lk, pf.cd.gg, pf.cd.sg, pf.cd.ls
  for i = 1, l do
    local oi = u0[i]
    if oi == lk or oi == gg or oi == sg or oi == ls then
      u2[i] = (u2[i] - kb) % 65536
    end
  end
  for wx = 1, l do
    u0[wx] = (u0[wx] + wm) % 256
    u1[wx] = (u1[wx] + wm) % 65536
    u2[wx] = (u2[wx] + wm) % 65536
    u3[wx] = (u3[wx] + wm) % 65536
    u4[wx] = (u4[wx] + wm) % 65536
  end
  if BC > 0 then
    if nc then
      nc[1], nc[2], nc[3], nc[4], nc[5] = u0, u1, u2, u3, u4
      nc[6], nc[7], nc[8] = blk.sp, blk.ep, wm
    else
      nc = {u0, u1, u2, u3, u4, blk.sp, blk.ep, wm}
    end
    E.bch[ck] = nc
    E.bq[#E.bq + 1] = ck
  end
  E.ww, E.w0, E.w1, E.w2, E.w3 = u0, u1, u2, u3, u4
  E.bp, E.be = blk.sp, blk.ep
  E.br = wm
end
"#;
