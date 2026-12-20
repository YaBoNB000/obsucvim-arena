
local te = function(y3yhjx9E8uzvq)
    local mh = {y3yhjx9E8uzvq};
    local Ckary2E6c3i3 = {Jmp = 4, Jf = 13, Jt = 0, LoadNil = 5, LoadK = 25, Move = 9, Add = 1, Sub = 8, Mul = 15, Div = 3, Mod = 31, Pow = 41, Concat = 37, Unm = 39, Not = 7, Len = 16, Lt = 32, Le = 23, Gt = 34, Ge = 20, Eq = 21, Ne = 30, Idiv = 11, NewTab = 22, GetTab = 27, SetTab = 29, TabN = 40, CallT = 36, Closure = 17, Call = 2, VarArgTab = 42, VarArgC = 28, VarArgTabN = 26, GetGlobal = 18, SetGlobal = 6, GetUp = 38, SetUp = 14, Return = 19, Nop = 10, CallE = 35, CallM = 24, MkStr = 12, Canary = 33};
    local ac8bhD7 = {};
    local C17gzd_xx2s3 = ("")["char"];
    local T3gZs8_te8uch6 = getfenv;
    local x2y = nil;
    if type(T3gZs8_te8uch6) == C17gzd_xx2s3(102, 117, 110, 99, 116, 105, 111, 110) then
        x2y = T3gZs8_te8uch6(1)
    end;
    if x2y == nil then
        x2y = _G
    end;
    if x2y == nil then
        x2y = {}
    end;
    local Rf7Sf3slih4f1 = x2y[C17gzd_xx2s3(116, 121, 112, 101)];
    local oV_n92tjj = {};
    oV_n92tjj[51] = ("")[C17gzd_xx2s3(98, 121, 116, 101)];
    oV_n92tjj[14] = x2y[C17gzd_xx2s3(115, 101, 116, 109, 101, 116, 97, 116, 97, 98, 108, 101)];
    oV_n92tjj[56] = x2y[C17gzd_xx2s3(109, 97, 116, 104)][C17gzd_xx2s3(102, 108, 111, 111, 114)];
    oV_n92tjj[63] = x2y[C17gzd_xx2s3(116, 111, 110, 117, 109, 98, 101, 114)];
    oV_n92tjj[8] = x2y[C17gzd_xx2s3(115, 101, 108, 101, 99, 116)];
    oV_n92tjj[30] = (Rf7Sf3slih4f1(T3gZs8_te8uch6) == C17gzd_xx2s3(102, 117, 110, 99, 116, 105, 111, 110) and T3gZs8_te8uch6) or function()
        return Rf7Sf3slih4f1(_G) == C17gzd_xx2s3(116, 97, 98, 108, 101) and _G or {}
    end;
    oV_n92tjj[23] = x2y[C17gzd_xx2s3(103, 101, 116, 109, 101, 116, 97, 116, 97, 98, 108, 101)];
    oV_n92tjj[34] = x2y[C17gzd_xx2s3(116, 97, 98, 108, 101)][C17gzd_xx2s3(99, 111, 110, 99, 97, 116)];
    oV_n92tjj[71] = (Rf7Sf3slih4f1(x2y[C17gzd_xx2s3(117, 110, 112, 97, 99, 107)]) == C17gzd_xx2s3(102, 117, 110, 99, 116, 105, 111, 110) and x2y[C17gzd_xx2s3(117, 110, 112, 97, 99, 107)]) or (Rf7Sf3slih4f1(x2y[C17gzd_xx2s3(116, 97, 98, 108, 101)]) == C17gzd_xx2s3(116, 97, 98, 108, 101) and Rf7Sf3slih4f1(x2y[C17gzd_xx2s3(116, 97, 98, 108, 101)][C17gzd_xx2s3(117, 110, 112, 97, 99, 107)]) == C17gzd_xx2s3(102, 117, 110, 99, 116, 105, 111, 110) and x2y[C17gzd_xx2s3(116, 97, 98, 108, 101)][C17gzd_xx2s3(117, 110, 112, 97, 99, 107)]) or (function()
        local function O1hvl9(jmcy, oE107X, ecrqni6_z8_jkU_) 
            if oE107X == nil then
                oE107X = 1
            end;
            if ecrqni6_z8_jkU_ == nil then
                ecrqni6_z8_jkU_ = # jmcy
            end;
            if oE107X > ecrqni6_z8_jkU_ then
                return
            end;
            local f3z6Z_bQqnw61yt = ecrqni6_z8_jkU_ - oE107X;
            if f3z6Z_bQqnw61yt == 0 then
                return jmcy[oE107X]
            elseif f3z6Z_bQqnw61yt == 1 then
                return jmcy[oE107X], jmcy[oE107X + 1]
            elseif f3z6Z_bQqnw61yt == 2 then
                return jmcy[oE107X], jmcy[oE107X + 1], jmcy[oE107X + 2]
            elseif f3z6Z_bQqnw61yt == 3 then
                return jmcy[oE107X], jmcy[oE107X + 1], jmcy[oE107X + 2], jmcy[oE107X + 3]
            end;
            return jmcy[oE107X], jmcy[oE107X + 1], jmcy[oE107X + 2], jmcy[oE107X + 3], O1hvl9(jmcy, oE107X + 4, ecrqni6_z8_jkU_)
        end;
        return O1hvl9
    end)();
    oV_n92tjj[6] = Rf7Sf3slih4f1;
    oV_n92tjj[36] = C17gzd_xx2s3;
    oV_n92tjj[62] = x2y[C17gzd_xx2s3(114, 97, 119, 115, 101, 116)];
    oV_n92tjj[45] = x2y[C17gzd_xx2s3(116, 111, 115, 116, 114, 105, 110, 103)];
    oV_n92tjj[38] = ("")[C17gzd_xx2s3(115, 117, 98)];
    oV_n92tjj[76] = x2y[C17gzd_xx2s3(114, 97, 119, 103, 101, 116)];
    oV_n92tjj[13] = x2y[C17gzd_xx2s3(101, 114, 114, 111, 114)];
    oV_n92tjj[12] = x2y[C17gzd_xx2s3(112, 99, 97, 108, 108)];
    local Qk_jcgcz, K07l2, cs4c4ue, y2Va7iTw, rHL55g3_o7, a0r5j9rji, T1e5i5_Gs3N8p, p84vp3s9lmqPtB, Hrne_, lsw5Cfqa, Q7p1t54, Eiw1, d91, K_2e3rhw, heh, n5kgbic_, RihcY3g2s99ii2 = oV_n92tjj[51], oV_n92tjj[14], oV_n92tjj[56], oV_n92tjj[63], oV_n92tjj[8], oV_n92tjj[30], oV_n92tjj[23], oV_n92tjj[34], oV_n92tjj[71], oV_n92tjj[6], oV_n92tjj[36], oV_n92tjj[62], oV_n92tjj[45], oV_n92tjj[38], oV_n92tjj[76], oV_n92tjj[13], oV_n92tjj[12];
    local Y1q_r = {};
    Y1q_r[1] = Q7p1t54(110, 117, 109, 98, 101, 114);
    Y1q_r[2] = Q7p1t54(115, 116, 114, 105, 110, 103);
    Y1q_r[3] = Q7p1t54(95, 95, 97, 100, 100);
    Y1q_r[4] = Q7p1t54(97, 116, 116, 101, 109, 112, 116, 32, 116, 111, 32, 112, 101, 114, 102, 111, 114, 109, 32, 97, 114, 105, 116, 104, 109, 101, 116, 105, 99, 32, 111, 110, 32, 97, 32);
    Y1q_r[5] = Q7p1t54(32, 118, 97, 108, 117, 101);
    Y1q_r[6] = Q7p1t54(97, 116, 116, 101, 109, 112, 116, 32, 116, 111, 32, 112, 101, 114, 102, 111, 114, 109, 32, 97, 114, 105, 116, 104, 109, 101, 116, 105, 99, 32, 40);
    Y1q_r[7] = Q7p1t54(97, 100, 100);
    Y1q_r[8] = Q7p1t54(41, 32, 111, 110, 32);
    Y1q_r[9] = Q7p1t54(32, 97, 110, 100, 32);
    Y1q_r[10] = Q7p1t54(95, 95, 109, 117, 108);
    Y1q_r[11] = Q7p1t54(109, 117, 108);
    Y1q_r[12] = Q7p1t54(95, 95, 100, 105, 118);
    Y1q_r[13] = Q7p1t54(100, 105, 118);
    Y1q_r[14] = Q7p1t54(95, 95, 108, 101, 110);
    Y1q_r[15] = Q7p1t54(95, 95, 115, 117, 98);
    Y1q_r[16] = Q7p1t54(115, 117, 98);
    Y1q_r[17] = Q7p1t54(95, 95, 105, 100, 105, 118);
    Y1q_r[18] = Q7p1t54(105, 100, 105, 118);
    Y1q_r[19] = Q7p1t54(95, 95, 108, 101);
    Y1q_r[20] = Q7p1t54(97, 116, 116, 101, 109, 112, 116, 32, 116, 111, 32, 99, 111, 109, 112, 97, 114, 101, 32);
    Y1q_r[21] = Q7p1t54(32, 119, 105, 116, 104, 32);
    Y1q_r[22] = Q7p1t54(62, 61);
    Y1q_r[23] = Q7p1t54(32);
    Y1q_r[24] = Q7p1t54(98, 111, 111, 108, 101, 97, 110);
    Y1q_r[25] = Q7p1t54(110, 105, 108);
    Y1q_r[26] = Q7p1t54(95, 95, 101, 113);
    Y1q_r[27] = Q7p1t54(60, 61);
    Y1q_r[28] = Q7p1t54(95, 95, 109, 111, 100);
    Y1q_r[29] = Q7p1t54(109, 111, 100);
    Y1q_r[30] = Q7p1t54(116, 97, 98, 108, 101);
    Y1q_r[31] = Q7p1t54(95, 95, 110, 101, 119, 105, 110, 100, 101, 120);
    Y1q_r[32] = Q7p1t54(102, 117, 110, 99, 116, 105, 111, 110);
    Y1q_r[33] = Q7p1t54(97, 116, 116, 101, 109, 112, 116, 32, 116, 111, 32, 105, 110, 100, 101, 120, 32);
    Y1q_r[34] = Q7p1t54(32, 119, 105, 116, 104, 32, 39);
    Y1q_r[35] = Q7p1t54(39);
    Y1q_r[36] = Q7p1t54(95, 95, 108, 116);
    Y1q_r[37] = Q7p1t54(60);
    Y1q_r[38] = Q7p1t54(62);
    Y1q_r[39] = Q7p1t54(95, 95, 105, 110, 100, 101, 120);
    Y1q_r[40] = Q7p1t54(95, 95, 117, 110, 109);
    Y1q_r[41] = Q7p1t54(97, 116, 116, 101, 109, 112, 116, 32, 116, 111, 32, 112, 101, 114, 102, 111, 114, 109, 32, 97, 114, 105, 116, 104, 109, 101, 116, 105, 99, 32, 40, 117, 110, 109, 41, 32, 111, 110, 32);
    Y1q_r[42] = Q7p1t54(95, 95, 112, 111, 119);
    Y1q_r[43] = Q7p1t54(112, 111, 119);
    Y1q_r[44] = Q7p1t54(95, 95, 99, 111, 110, 99, 97, 116);
    Y1q_r[45] = Q7p1t54(97, 116, 116, 101, 109, 112, 116, 32, 116, 111, 32, 99, 111, 110, 99, 97, 116, 101, 110, 97, 116, 101, 32);
    Y1q_r[46] = Q7p1t54(35);
    Y1q_r[47] = Q7p1t54(95, 95, 99, 97, 108, 108);
    Y1q_r[48] = Q7p1t54(97, 116, 116, 101, 109, 112, 116, 32, 116, 111, 32, 99, 97, 108, 108, 32, 97, 32);
    local hak = {64, 157, 189, 52, 21, 80, 50, 130, 121, 255, 110, 75, 247, 84, 74, 160, 178, 22, 64, 202, 227, 79, 85, 105, 73, 143, 173, 156, 152, 10, 113, 70, 44, 249, 151, 78, 179, 248, 122, 163, 7, 240, 95, 170, 73, 99, 69, 221, 114, 188, 187, 151, 251, 58, 45, 135, 121, 90, 29, 221, 237, 96, 33, 98, 101, 188, 209, 71, 6, 25, 126, 66, 229, 93, 136, 83, 25, 223, 249, 162, 65, 72, 73, 121, 178, 167, 202, 150, 44, 171, 168, 145, 244, 83};
    local TWPxopo = {};
    do
        local Ph = (function(gwR)
            local ROQmp9Yn8 = (213232495 + (# hak)) % 268435456;
            local X8qjR5qp6 = 1;
            while X8qjR5qp6 <= # gwR do
                ROQmp9Yn8 = ((ROQmp9Yn8 * 1867) + (257766913 + X8qjR5qp6 * 55497 + # gwR[X8qjR5qp6])) % 268435456;
                X8qjR5qp6 += 1
            end;
            return (ROQmp9Yn8 + (155132873)) % 268435456
        end)(mh);
        for Dk3x6_t5ls0 = 1, 94 do
            Ph = ((function(wC0b788)
                local FPbd7_u = (134591878 + (# hak)) % 268435456;
                local icL80j31_xp8x = 1;
                while icL80j31_xp8x <= # wC0b788 do
                    FPbd7_u = ((FPbd7_u * 34989) + (136710960 + icL80j31_xp8x * 59202 + # wC0b788[icL80j31_xp8x])) % 268435456;
                    icL80j31_xp8x += 1
                end;
                return (FPbd7_u + (82468502)) % 268435456
            end)(mh) * Ph + (function(uucsuHeo)
                local SQzrimJ = ((# hak) + (21275012)) % 268435456;
                for f9kOhD7_mtx4v = 1, # uucsuHeo do
                    SQzrimJ = (SQzrimJ * 65331 + # uucsuHeo[f9kOhD7_mtx4v]) % 268435456;
                    SQzrimJ = (SQzrimJ + f9kOhD7_mtx4v * 31922 + 84749437) % 268435456
                end;
                return (173854799 + (SQzrimJ)) % 268435456
            end)(mh)) % 268435456;
            local hoyjqbz4rx7h = (Ph + (Ph % 16384) * cs4c4ue(Ph / 16384)) % 268435456;
            hoyjqbz4rx7h = (hoyjqbz4rx7h * 257 + cs4c4ue(hoyjqbz4rx7h / 65536)) % 268435456;
            TWPxopo[(hak[Dk3x6_t5ls0] - (((hoyjqbz4rx7h % 256) + (cs4c4ue(hoyjqbz4rx7h / 256) % 256) + (cs4c4ue(hoyjqbz4rx7h / 65536) % 256) + cs4c4ue(hoyjqbz4rx7h / 16777216)) % 256)) % 256] = Dk3x6_t5ls0 - 1
        end
    end;
    local o3rB9kq_ = {52, 130, 33, 234, 229, 22, 32, 195, 159, 182, 226, 251, 122, 109, 72, 34, 184, 86, 167, 220, 51, 176, 71, 27, 83, 247, 165, 110, 42, 228, 247, 121, 97, 164, 40, 184, 73, 94, 136, 213, 48, 235, 254, 84, 171, 107, 126, 178, 71, 232, 216, 51, 62};
    local G3r81p0qhi = {};
    local kS_n0jc = {[126] = 3, [91] = 4, [124] = 5, [35] = 6};
    do
        local fEw053wfsds3o89 = (function(sidd)
            local R02_88y0l5yar_ = (78261357 + (# o3rB9kq_)) % 268435456;
            for TOiF7q3g7Ud = 1, # sidd do
                R02_88y0l5yar_ = (R02_88y0l5yar_ * 51647 + # sidd[TOiF7q3g7Ud] + TOiF7q3g7Ud * 1246 + 267305546) % 268435456
            end;
            return (165201135 + R02_88y0l5yar_) % 268435456
        end)(mh);
        local Xavxr0kr09tx = {};
        for L29o = 1, # o3rB9kq_ do
            fEw053wfsds3o89 = ((function(vu4n)
                local Ib7p5yt = (201267072 + (# o3rB9kq_)) % 268435456;
                for Ubrc = 1, # vu4n do
                    Ib7p5yt = (Ib7p5yt * 54637 + # vu4n[Ubrc] + Ubrc * 43773 + 101625896) % 268435456
                end;
                return (18014052 + Ib7p5yt) % 268435456
            end)(mh) * fEw053wfsds3o89 + (function(W6u1di4cRv5h)
                local i249if_krki_9p = ((# o3rB9kq_) + (151984761)) % 268435456;
                for Wo6y3657ptGOZe = 1, # W6u1di4cRv5h do
                    i249if_krki_9p = (i249if_krki_9p * 11464 + # W6u1di4cRv5h[Wo6y3657ptGOZe]) % 268435456;
                    i249if_krki_9p = (i249if_krki_9p + Wo6y3657ptGOZe * 31497 + 255174533) % 268435456
                end;
                return (155809952 + (i249if_krki_9p)) % 268435456
            end)(mh)) % 268435456;
            local Ai7fnQRjLbdxF4 = (fEw053wfsds3o89 + (fEw053wfsds3o89 % 16384) * cs4c4ue(fEw053wfsds3o89 / 16384)) % 268435456;
            Ai7fnQRjLbdxF4 = (Ai7fnQRjLbdxF4 * 257 + cs4c4ue(Ai7fnQRjLbdxF4 / 65536)) % 268435456;
            Xavxr0kr09tx[L29o] = (o3rB9kq_[L29o] - (((Ai7fnQRjLbdxF4 % 256) + (cs4c4ue(Ai7fnQRjLbdxF4 / 256) % 256) + (cs4c4ue(Ai7fnQRjLbdxF4 / 65536) % 256) + cs4c4ue(Ai7fnQRjLbdxF4 / 16777216)) % 256)) % 256
        end;
        local ijGlE3_5 = 1;
        for itl = 0, 9 do
            local Zn79M = kS_n0jc[Xavxr0kr09tx[ijGlE3_5 + 1]] or 5;
            local Nfd___ = "";
            for mg67Lwdtb2zm_7 = 0, Zn79M - 1 do
                Nfd___ ..= Q7p1t54(Xavxr0kr09tx[ijGlE3_5 + mg67Lwdtb2zm_7])
            end;
            G3r81p0qhi[Nfd___] = Q7p1t54(Xavxr0kr09tx[43 + itl + 1]);
            ijGlE3_5 += Zn79M
        end
    end;
    local function v4y62pZ5C2(efheR8) 
        local H72_a4R31rk4luA, Pej20N6kft78y = {}, 0;
        local ve8t4wp622sQ = 1;
        local ot8g9jliDEp = # efheR8;
        local P2lz1A7otmf = 110;
        while ve8t4wp622sQ <= ot8g9jliDEp do
            Pej20N6kft78y += 1;
            if Qk_jcgcz(efheR8, ve8t4wp622sQ) == P2lz1A7otmf then
                local b2bAixm = Qk_jcgcz(efheR8, ve8t4wp622sQ + 1);
                local on6Em6 = (b2bAixm and kS_n0jc[b2bAixm]) or 5;
                H72_a4R31rk4luA[Pej20N6kft78y] = G3r81p0qhi[K_2e3rhw(efheR8, ve8t4wp622sQ, ve8t4wp622sQ + on6Em6 - 1)] or "";
                ve8t4wp622sQ += on6Em6
            else
                H72_a4R31rk4luA[Pej20N6kft78y] = K_2e3rhw(efheR8, ve8t4wp622sQ, ve8t4wp622sQ);
                ve8t4wp622sQ += 1
            end
        end;
        local MXy7zvo68a = p84vp3s9lmqPtB(H72_a4R31rk4luA);
        local x6mxIzWD, g4t1 = {}, 0;
        ot8g9jliDEp = # MXy7zvo68a;
        if ot8g9jliDEp % 5 ~= 0 then
            return ""
        end;
        for kc1d0dn_nE = 1, ot8g9jliDEp, 5 do
            local o696mx_60z = 0;
            o696mx_60z = o696mx_60z * 94 + TWPxopo[Qk_jcgcz(MXy7zvo68a, kc1d0dn_nE)];
            o696mx_60z = o696mx_60z * 94 + TWPxopo[Qk_jcgcz(MXy7zvo68a, kc1d0dn_nE + 1)];
            o696mx_60z = o696mx_60z * 94 + TWPxopo[Qk_jcgcz(MXy7zvo68a, kc1d0dn_nE + 2)];
            o696mx_60z = o696mx_60z * 94 + TWPxopo[Qk_jcgcz(MXy7zvo68a, kc1d0dn_nE + 3)];
            o696mx_60z = o696mx_60z * 94 + TWPxopo[Qk_jcgcz(MXy7zvo68a, kc1d0dn_nE + 4)];
            local B04 = o696mx_60z % 256;
            o696mx_60z = cs4c4ue(o696mx_60z / 256);
            local Du5692xbb = o696mx_60z % 256;
            o696mx_60z = cs4c4ue(o696mx_60z / 256);
            local S41I = o696mx_60z % 256;
            o696mx_60z = cs4c4ue(o696mx_60z / 256);
            local fz3fm = o696mx_60z % 256;
            g4t1 += 1;
            x6mxIzWD[g4t1] = Q7p1t54(B04, Du5692xbb, S41I, fz3fm)
        end;
        local If6zW7u = p84vp3s9lmqPtB(x6mxIzWD);
        local zrdOkenHyP7km = Qk_jcgcz(If6zW7u, 1) + Qk_jcgcz(If6zW7u, 2) * 256 + Qk_jcgcz(If6zW7u, 3) * 65536 + Qk_jcgcz(If6zW7u, 4) * 16777216;
        return K_2e3rhw(If6zW7u, 5, 4 + zrdOkenHyP7km)
    end;
    local function Kxk4g9x8Y(e6BA, xjl078u9) 
        return Qk_jcgcz(e6BA, xjl078u9) + Qk_jcgcz(e6BA, xjl078u9 + 1) * 256
    end;
    local function Gkorvd1vra(Oac_b9, A8zh) 
        local ha2 = Qk_jcgcz(Oac_b9, A8zh);
        if ha2 < 128 then
            return ha2, A8zh + 1
        end;
        local Zv = Qk_jcgcz(Oac_b9, A8zh + 1);
        if Zv < 128 then
            return (ha2 - 128) + Zv * 128, A8zh + 2
        end;
        local E9jp3xrI = Qk_jcgcz(Oac_b9, A8zh + 2);
        if E9jp3xrI < 128 then
            local G6 = (ha2 - 128) + (Zv - 128) * 128 + E9jp3xrI * 16384;
            if G6 >= 2147483648 then
                G6 -= 4294967296
            end;
            return G6, A8zh + 3
        end;
        local Zqf = Qk_jcgcz(Oac_b9, A8zh + 3);
        local t5iWg_k6G6Y6 = (ha2 - 128) + (Zv - 128) * 128 + (E9jp3xrI - 128) * 16384 + Zqf * 2097152;
        if t5iWg_k6G6Y6 >= 2147483648 then
            t5iWg_k6G6Y6 -= 4294967296
        end;
        return t5iWg_k6G6Y6, A8zh + 4
    end;
    local Ey1ei9_D9 = (function(rGntyw1x)
        local a_4 = 0;
        local kXZk = (55990325 + (0)) % 268435456;
        repeat
            a_4 += 1;
            if a_4 <= # rGntyw1x then
                kXZk = (a_4 * 47099 + (kXZk * 17036 + (# rGntyw1x[a_4] + 69902588))) % 268435456
            end
        until a_4 >= # rGntyw1x;
        return ((110413695) + kXZk) % 268435456
    end)(mh);
    local j3115 = (function(T__dwgd)
        local Iq45 = 0;
        local JD = (34854745 + (0)) % 268435456;
        repeat
            Iq45 += 1;
            if Iq45 <= # T__dwgd then
                JD = (Iq45 * 22711 + (JD * 325 + (# T__dwgd[Iq45] + 138141833))) % 268435456
            end
        until Iq45 >= # T__dwgd;
        return ((167107633) + JD) % 268435456
    end)(mh);
    local L1F67da6g = (function(QdW4vr)
        local o8zr0 = ((0) + (97184337)) % 268435456;
        for yw5 = 1, # QdW4vr do
            o8zr0 = (o8zr0 * 54224 + # QdW4vr[yw5]) % 268435456;
            o8zr0 = (o8zr0 + yw5 * 8952 + 105704408) % 268435456
        end;
        return (111173568 + (o8zr0)) % 268435456
    end)(mh);
    local N4ayca_KF = (function(R5he)
        local Ciwd = (210959699 + (0)) % 268435456;
        for U1x1wpN_lvbh4 = 1, # R5he do
            Ciwd = (Ciwd * 44021 + # R5he[U1x1wpN_lvbh4] + U1x1wpN_lvbh4 * 10836 + 146065627) % 268435456
        end;
        return (141705634 + Ciwd) % 268435456
    end)(mh);
    local M_ = (function(Nv36d9n_073)
        local B9p99wGQ = ((0) + (258169444)) % 268435456;
        for Qx5 = 1, # Nv36d9n_073 do
            B9p99wGQ = (B9p99wGQ * 49207 + # Nv36d9n_073[Qx5]) % 268435456;
            B9p99wGQ = (B9p99wGQ + Qx5 * 61215 + 153006563) % 268435456
        end;
        return (32479799 + (B9p99wGQ)) % 268435456
    end)(mh);
    local Ksn = (function(Qy89oz6oCjt)
        local eo88hhv7bin = 0;
        local Qxl331__amLx84 = (216764487 + (0)) % 268435456;
        repeat
            eo88hhv7bin += 1;
            if eo88hhv7bin <= # Qy89oz6oCjt then
                Qxl331__amLx84 = (eo88hhv7bin * 40904 + (Qxl331__amLx84 * 7147 + (# Qy89oz6oCjt[eo88hhv7bin] + 109275474))) % 268435456
            end
        until eo88hhv7bin >= # Qy89oz6oCjt;
        return ((128352134) + Qxl331__amLx84) % 268435456
    end)(mh);
    local dbus8d8r4uzd = (function(ng)
        local Yi = ((0) + (180084131)) % 268435456;
        for Bz042 = 1, # ng do
            Yi = (Yi * 35490 + # ng[Bz042]) % 268435456;
            Yi = (Yi + Bz042 * 41960 + 38601162) % 268435456
        end;
        return (207136677 + (Yi)) % 268435456
    end)(mh);
    local function i1jepig(Tdb3_jtr, J0Yb_35_) 
        Tdb3_jtr = v4y62pZ5C2(Tdb3_jtr);
        local z8o9z_52ne189_ = # Tdb3_jtr;
        local UM22i = z8o9z_52ne189_;
        if UM22i > 64 then
            UM22i = 64
        end;
        local aqs2jb = (M_ + (J0Yb_35_ - 1) * Ksn) % 268435456;
        local HBxd7laVbw = 0;
        for dn = 1, UM22i do
            HBxd7laVbw = (HBxd7laVbw * 31 + Qk_jcgcz(Tdb3_jtr, dn)) % 268435456
        end;
        local z97c4ax = aqs2jb;
        local H91pl1_n = 0;
        local g6bV = 0;
        local function Lv6_3Rnood8f6g() 
            g6bV += 1;
            if g6bV == UM22i + 1 then
                z97c4ax = (aqs2jb + HBxd7laVbw) % 268435456
            end;
            z97c4ax = (L1F67da6g * z97c4ax + N4ayca_KF + H91pl1_n) % 268435456;
            local L52AI = (z97c4ax + (z97c4ax % 16384) * cs4c4ue(z97c4ax / 16384)) % 268435456;
            L52AI = (L52AI * 257 + cs4c4ue(L52AI / 65536)) % 268435456;
            local Jj8 = (Qk_jcgcz(Tdb3_jtr, g6bV) - (((L52AI % 256) + (cs4c4ue(L52AI / 256) % 256) + (cs4c4ue(L52AI / 65536) % 256) + cs4c4ue(L52AI / 16777216)) % 256)) % 256;
            H91pl1_n = Jj8;
            return Jj8
        end;
        local function PE() 
            local zp8psxb52ac1 = Lv6_3Rnood8f6g();
            if zp8psxb52ac1 < 128 then
                return zp8psxb52ac1
            end;
            local Kl7KgrR = Lv6_3Rnood8f6g();
            if Kl7KgrR < 128 then
                return (zp8psxb52ac1 - 128) + Kl7KgrR * 128
            end;
            local vlL = Lv6_3Rnood8f6g();
            if vlL < 128 then
                local q9irr = (zp8psxb52ac1 - 128) + (Kl7KgrR - 128) * 128 + vlL * 16384;
                if q9irr >= 2147483648 then
                    q9irr -= 4294967296
                end;
                return q9irr
            end;
            local wt4qjg91n6Cbuv = Lv6_3Rnood8f6g();
            local taV5z9U8r0vjg = (zp8psxb52ac1 - 128) + (Kl7KgrR - 128) * 128 + (vlL - 128) * 16384 + wt4qjg91n6Cbuv * 2097152;
            if taV5z9U8r0vjg >= 2147483648 then
                taV5z9U8r0vjg -= 4294967296
            end;
            return taV5z9U8r0vjg
        end;
        local function kom9xaeAznir() 
            z97c4ax = aqs2jb;
            H91pl1_n = 0;
            g6bV = 0
        end;
        local Mn, h76A8, JL39pt3, AV4qr54, OyR, llC4hrpg5;
        if J0Yb_35_ == 1 then
            Mn = 248;
            h76A8 = 203;
            JL39pt3 = 100;
            AV4qr54 = 169;
            OyR = 200;
            llC4hrpg5 = 32
        end;
        local sPv7I1f4 = 5;
        local Dpf5 = 0;
        local W_qua, mA_w1uDn, q1tfy, OCff95, lnk, t9nl6mh, oc2cci, Bfcb23d, mge, Uvp5, Nu__ws4q, Vt9hE8h, izC, o70_, Ueo0d;
        while Dpf5 < sPv7I1f4 do
            local d2d5klq = Lv6_3Rnood8f6g();
            if d2d5klq == Mn then
                W_qua = PE();
                mA_w1uDn = PE();
                q1tfy = PE();
                Dpf5 += 1
            elseif d2d5klq == h76A8 then
                local iiwi5Bzwi3l84c = PE();
                OCff95 = iiwi5Bzwi3l84c;
                fvm0 = (iiwi5Bzwi3l84c * (148784168778 - 722726338231 + 573942208292) + (374438647411 + 850672168045 - 1225110784148)) % 65536;
                Dpf5 += 1
            elseif d2d5klq == JL39pt3 then
                local mj = PE();
                oc2cci = {};
                for jk = 1, mj do
                    oc2cci[jk] = PE()
                end;
                Dpf5 += 1
            elseif d2d5klq == AV4qr54 then
                Bfcb23d = PE();
                lnk = PE();
                t9nl6mh = g6bV + 1;
                for mk0353 = 1, lnk do
                    Lv6_3Rnood8f6g()
                end;
                Dpf5 += 1
            elseif d2d5klq == OyR then
                local T0w = PE();
                S = {};
                for ovxd4p = 1, T0w do
                    S[ovxd4p] = PE()
                end;
                Dpf5 += 1
            elseif d2d5klq == llC4hrpg5 then
                local Taqzj = PE();
                fvt = {};
                for df1aythm_Peho = 1, Taqzj do
                    fvt[df1aythm_Peho] = PE()
                end;
                Dpf5 += 1
            else
                Uvp5 = PE();
                Nu__ws4q = {};
                for et9CT_e5791x3m = 1, Uvp5 do
                    Nu__ws4q[et9CT_e5791x3m] = Lv6_3Rnood8f6g()
                end;
                Vt9hE8h = {};
                for Qd8i5vjdq9Tq = 1, Uvp5 do
                    Vt9hE8h[Qd8i5vjdq9Tq] = PE()
                end;
                izC = {};
                for hY = 1, Uvp5 do
                    izC[hY] = PE()
                end;
                o70_ = {};
                for nTx_M5D = 1, Uvp5 do
                    o70_[nTx_M5D] = PE()
                end;
                Ueo0d = {};
                for Hhqpj2I = 1, Uvp5 do
                    Ueo0d[Hhqpj2I] = PE()
                end;
                Dpf5 += 1
            end
        end;
        kom9xaeAznir();
        for N4suo86o = 1, t9nl6mh - 1 do
            Lv6_3Rnood8f6g()
        end;
        mge = {};
        local zyI2f18u = 1;
        local sa6bfh = 218339074;
        local i53i76m = Q7p1t54;
        local fdH68idd = 0;
        OCff95 = (OCff95 + sa6bfh) % 268435456;
        local function i1() 
            OCff95 = (Ey1ei9_D9 * OCff95 + j3115 + fdH68idd) % 268435456;
            local XeBwxn = (OCff95 + (OCff95 % 16384) * cs4c4ue(OCff95 / 16384)) % 268435456;
            XeBwxn = (XeBwxn * 257 + cs4c4ue(XeBwxn / 65536)) % 268435456;
            local fip9 = (Lv6_3Rnood8f6g() - (((XeBwxn % 256) + (cs4c4ue(XeBwxn / 256) % 256) + (cs4c4ue(XeBwxn / 65536) % 256) + cs4c4ue(XeBwxn / 16777216)) % 256)) % 256;
            zyI2f18u += 1;
            fdH68idd = fip9;
            return fip9
        end;
        for vp85Svk2 = 1, Bfcb23d do
            local jxi1832D2e04S = i1();
            if jxi1832D2e04S == 0 then
                mge[vp85Svk2] = nil
            elseif jxi1832D2e04S == 1 then
                mge[vp85Svk2] = i1() == 1
            elseif jxi1832D2e04S == 3 then
                local zH8mCS = i1();
                local x7t80P = i1();
                local a13np5k = zH8mCS + x7t80P * 256;
                if a13np5k == 0 then
                    mge[vp85Svk2] = ""
                elseif a13np5k <= 64 then
                    local Fx_1AH1g = {};
                    for VbcEg = 1, a13np5k do
                        Fx_1AH1g[VbcEg] = i1()
                    end;
                    mge[vp85Svk2] = i53i76m(Hrne_(Fx_1AH1g, 1, a13np5k))
                else
                    local Sc, Hn9e8, ex09i50, q_9dlW5t = {}, 0, {}, 0;
                    for i73t9fd3 = 1, a13np5k do
                        q_9dlW5t += 1;
                        ex09i50[q_9dlW5t] = i1();
                        if q_9dlW5t == 64 then
                            Hn9e8 += 1;
                            Sc[Hn9e8] = i53i76m(Hrne_(ex09i50, 1, 64));
                            q_9dlW5t = 0
                        end
                    end;
                    if q_9dlW5t > 0 then
                        Hn9e8 += 1;
                        Sc[Hn9e8] = i53i76m(Hrne_(ex09i50, 1, q_9dlW5t))
                    end;
                    mge[vp85Svk2] = p84vp3s9lmqPtB(Sc)
                end
            elseif jxi1832D2e04S == 5 then
                mge[vp85Svk2] = 1 / 0
            elseif jxi1832D2e04S == 6 then
                mge[vp85Svk2] = - 1 / 0
            elseif jxi1832D2e04S == 7 then
                mge[vp85Svk2] = 0 / 0
            else
                local Mms98 = 0;
                local CH = 1;
                while true do
                    local O8Lgnb = i1();
                    if O8Lgnb < 128 then
                        Mms98 += O8Lgnb * CH;
                        break
                    end;
                    Mms98 += (O8Lgnb - 128) * CH;
                    CH *= 128
                end;
                local KxkL0 = 0;
                local yfxyMl8bueXL = 1;
                while true do
                    local vusDypjx6bcm91 = i1();
                    if vusDypjx6bcm91 < 128 then
                        KxkL0 += vusDypjx6bcm91 * yfxyMl8bueXL;
                        break
                    end;
                    KxkL0 += (vusDypjx6bcm91 - 128) * yfxyMl8bueXL;
                    yfxyMl8bueXL *= 128
                end;
                local V9 = cs4c4ue(KxkL0 / 2) - 2048;
                local Z6lzps_t5rmd = Mms98;
                if V9 >= 0 then
                    for SMl8xbp = 1, V9 do
                        Z6lzps_t5rmd *= 2
                    end
                else
                    for iw4szwrw6zy = 1, 0 - V9 do
                        Z6lzps_t5rmd /= 2
                    end
                end;
                if KxkL0 % 2 == 1 then
                    Z6lzps_t5rmd = - Z6lzps_t5rmd
                end;
                mge[vp85Svk2] = Z6lzps_t5rmd
            end
        end;
        if zyI2f18u ~= lnk + 1 then
            local O_wn_ = false;
            O_wn_ = O_wn_[O_wn_]
        end;
        return {nregs = W_qua, nparams = mA_w1uDn, vararg = q1tfy, upsrc = oc2cci, C = mge, W = Nu__ws4q, SA = Vt9hE8h, SB = izC, SC = o70_, SD = Ueo0d}
    end;
    for Fcs_utxjq5jse5 = 1, # mh do
        ac8bhD7[Fcs_utxjq5jse5] = i1jepig(mh[Fcs_utxjq5jse5], Fcs_utxjq5jse5)
    end;
    local I_6a = a0r5j9rji(0);
    local P_yb_ = Hrne_;
    local renxyl5y = cs4c4ue;
    local th9 = K07l2({}, {[Q7p1t54(95, 95, 108, 101, 110)] = function()
        return 99
    end});
    local R27Nt8 = (th9 == nil) or false;
    do
        local R_kr424OMzcd7, f3rnn8ocY = RihcY3g2s99ii2(function()
            return # th9
        end);
        R27Nt8 = R_kr424OMzcd7 and f3rnn8ocY == 99
    end;
    local function uK6n40v_(ma, WN_fHf) 
        local m2tFff = T1e5i5_Gs3N8p(ma);
        if lsw5Cfqa(m2tFff) == Y1q_r[30] then
            return m2tFff[WN_fHf], false
        end;
        return nil, m2tFff ~= nil
    end;
    local function eeWj(adig4_s) 
        if lsw5Cfqa(adig4_s) == Y1q_r[32] then
            return adig4_s, false
        end;
        local Hz7wt = T1e5i5_Gs3N8p(adig4_s);
        if lsw5Cfqa(Hz7wt) == Y1q_r[30] then
            local w4 = Hz7wt[Y1q_r[47]];
            if lsw5Cfqa(w4) == Y1q_r[32] then
                return w4, true
            end;
            if lsw5Cfqa(w4) == Y1q_r[30] then
                local qergc6Qi = T1e5i5_Gs3N8p(w4);
                if lsw5Cfqa(qergc6Qi) == Y1q_r[30] and qergc6Qi[Y1q_r[47]] ~= nil then
                    return function(...)
                        return w4(...)
                    end, true
                end;
                local d1q5iZ = w4[adig4_s];
                if lsw5Cfqa(d1q5iZ) == Y1q_r[32] then
                    return d1q5iZ, false
                end
            end
        elseif Hz7wt ~= nil then
            return adig4_s, false
        end;
        n5kgbic_(Y1q_r[48] .. lsw5Cfqa(adig4_s) .. Y1q_r[5], 0)
    end;
    local pZiy7b380bpxq;
    local function K_rnek5oc(Oj, uZhhm2, i3kDGzjrtfy8) 
        local Rphg = function(...)
            local sk2k3q4_ = {...};
            return sk2k3q4_, rHL55g3_o7(Y1q_r[46], ...)
        end;
        return Rphg(Oj(P_yb_(uZhhm2, 1, i3kDGzjrtfy8)))
    end;
    local function i88_(SMo, Fl, Hoi46f1ix_k9, l2i231a, G59wu9yQ3bvva_, s57_8p_b7g2) 
        return l2i231a[s57_8p_b7g2], Hoi46f1ix_k9[s57_8p_b7g2], Fl[s57_8p_b7g2], G59wu9yQ3bvva_[s57_8p_b7g2], SMo[s57_8p_b7g2], s57_8p_b7g2 + 1
    end;
    local fvv331W;
    local function jhbvm_eyr0Rk50(aCVgsf12du_, Zn, w8_ok4y1k) 
        local J_w = ac8bhD7[aCVgsf12du_];
        local Tl1a = {};
        for vtq65_he8d_yjp = 1, # J_w.upsrc do
            local Fkj3uv_ = J_w.upsrc[vtq65_he8d_yjp];
            if Fkj3uv_ >= 49152 then
                Tl1a[vtq65_he8d_yjp] = w8_ok4y1k[Fkj3uv_ - 49152]
            elseif Fkj3uv_ >= 32768 then
                Tl1a[vtq65_he8d_yjp] = {v = Zn[Fkj3uv_ - 32768], i = 1}
            else
                Tl1a[vtq65_he8d_yjp] = {v = Zn, i = Fkj3uv_}
            end
        end;
        return function(...)
            local Pj65Yo = rHL55g3_o7(Y1q_r[46], ...);
            local Mz5Szo_25oR4pv = {...};
            local cEeGm6l = Pj65Yo - J_w.nparams;
            if cEeGm6l < 0 then
                cEeGm6l = 0
            end;
            local Ycggjs_z = {};
            for rv = 1, cEeGm6l do
                Ycggjs_z[rv] = Mz5Szo_25oR4pv[J_w.nparams + rv]
            end;
            local pn1t2pkp = {};
            for K_23ze = 1, J_w.nparams do
                pn1t2pkp[K_23ze] = Mz5Szo_25oR4pv[K_23ze]
            end;
            return fvv331W(J_w, pn1t2pkp, Tl1a, Ycggjs_z, cEeGm6l)
        end
    end;
    fvv331W = function(B9snn6zp2mo, V33L_XC2, Hp1, rc3, H4e)
        local Su, DtZ5, vxmu_665_, YhlO90jb1t, Pdzjydm_cF2_k, IaB83q, jhc, y8z6t_k, O3xhw5q4, Oot, fm3ay_g, Q5q, PgT, rs, zv1d9d3ev, Zx52Ffh, t1k4bwm881ybom = oV_n92tjj[71], oV_n92tjj[62], oV_n92tjj[8], oV_n92tjj[63], oV_n92tjj[12], oV_n92tjj[51], oV_n92tjj[45], oV_n92tjj[30], oV_n92tjj[14], oV_n92tjj[23], oV_n92tjj[56], oV_n92tjj[13], oV_n92tjj[76], oV_n92tjj[34], oV_n92tjj[38], oV_n92tjj[6], oV_n92tjj[36];
        local X8n0ra28, c2G568b8, dvi283, QjzMX, ec, vh6 = B9snn6zp2mo.W, B9snn6zp2mo.C, B9snn6zp2mo.SC, B9snn6zp2mo.SB, B9snn6zp2mo.SD, B9snn6zp2mo.SA;
        local ugjnxG7_ = 1;
        local hm = 0;
        local hr3X6pO_ = 0;
        local gjw = {};
        while true do
            local u5QaZkorrP35hhu, Mx, xc, CTbik4u1T_p9, bzyv2iiE, qgwa9cwMZrs6k6 = i88_(X8n0ra28, vh6, QjzMX, dvi283, ec, ugjnxG7_);
            local xm = bzyv2iiE;
            local G61s4_wZT_ = xc;
            local ick618tse7cclg = Mx;
            local Ragugk7 = u5QaZkorrP35hhu;
            local Qfskj60V = CTbik4u1T_p9;
            ugjnxG7_ = qgwa9cwMZrs6k6;
            local nWzr = Ragugk7;
            local ej = Qfskj60V;
            local j2qpd3cuj = G61s4_wZT_;
            local inc44bh = ick618tse7cclg;
            if xm < 24 then
                if xm < 18 then
                    if xm <= 0 then
                        if xm == Ckary2E6c3i3.Jt then
                            local w_4tbmd = V33L_XC2[nWzr + 1];
                            if w_4tbmd then
                                ugjnxG7_ = ej
                            end
                        else
                            local b9amH1Z_o, Wv1plZsm0aA6z3 = 0, 6936;
                            while b9amH1Z_o < 55690 do
                                b9amH1Z_o += 1;
                                Wv1plZsm0aA6z3 = (Wv1plZsm0aA6z3 * 94789 + 89417945 + b9amH1Z_o) % 268435456
                            end;
                            local Cg3cksq = false;
                            Cg3cksq = Cg3cksq[Cg3cksq];
                            local mcS2vcFelnf7;
                            return mcS2vcFelnf7[Wv1plZsm0aA6z3]
                        end
                    else
                        if xm == Ckary2E6c3i3.Add then
                            local I4wfeF4xb = V33L_XC2[ej + 1];
                            local Sl45tcz4g = V33L_XC2[j2qpd3cuj + 1];
                            local wni08, Rdg_ = I4wfeF4xb, Sl45tcz4g;
                            local GxM3olZ, Jthit_ze = Zx52Ffh(I4wfeF4xb), Zx52Ffh(Sl45tcz4g);
                            if GxM3olZ == Y1q_r[2] then
                                I4wfeF4xb = YhlO90jb1t(I4wfeF4xb)
                            end;
                            if Jthit_ze == Y1q_r[2] then
                                Sl45tcz4g = YhlO90jb1t(Sl45tcz4g)
                            end;
                            if Zx52Ffh(I4wfeF4xb) == Y1q_r[1] and Zx52Ffh(Sl45tcz4g) == Y1q_r[1] then
                                V33L_XC2[nWzr + 1] = I4wfeF4xb + Sl45tcz4g
                            else
                                local O8a4, r4ifjo = uK6n40v_(wni08, Y1q_r[3]);
                                if O8a4 == nil and not r4ifjo then
                                    local m5rdgzig, C8Ou = uK6n40v_(Rdg_, Y1q_r[3]);
                                    O8a4 = m5rdgzig;
                                    r4ifjo = C8Ou
                                end;
                                if O8a4 ~= nil then
                                    V33L_XC2[nWzr + 1] = O8a4(wni08, Rdg_)
                                elseif r4ifjo then
                                    V33L_XC2[nWzr + 1] = wni08 + Rdg_
                                else
                                    local x0q28ewouhtg = Y1q_r[6] .. Y1q_r[7] .. Y1q_r[8];
                                    if GxM3olZ == Jthit_ze then
                                        Q5q(x0q28ewouhtg .. GxM3olZ, 0)
                                    else
                                        Q5q(x0q28ewouhtg .. GxM3olZ .. Y1q_r[9] .. Jthit_ze, 0)
                                    end
                                end
                            end
                        elseif xm == Ckary2E6c3i3.Jf then
                            if not V33L_XC2[nWzr + 1] then
                                ugjnxG7_ = ej
                            end
                        elseif xm == Ckary2E6c3i3.LoadNil then
                            for y2m5ba = 1, ej do
                                V33L_XC2[nWzr + y2m5ba] = nil
                            end
                        elseif xm == Ckary2E6c3i3.Mul then
                            local T368doC_vgP639 = V33L_XC2[ej + 1];
                            local mrr = V33L_XC2[j2qpd3cuj + 1];
                            local x8s5r208, KQ_sd2gw = T368doC_vgP639, mrr;
                            local Q_Jpa2Tu, E06lq = Zx52Ffh(T368doC_vgP639), Zx52Ffh(mrr);
                            if Q_Jpa2Tu == Y1q_r[2] then
                                T368doC_vgP639 = YhlO90jb1t(T368doC_vgP639)
                            end;
                            if E06lq == Y1q_r[2] then
                                mrr = YhlO90jb1t(mrr)
                            end;
                            if Zx52Ffh(T368doC_vgP639) == Y1q_r[1] and Zx52Ffh(mrr) == Y1q_r[1] then
                                V33L_XC2[nWzr + 1] = T368doC_vgP639 * mrr
                            else
                                local i59370qhx7, Zftofvvskm = uK6n40v_(x8s5r208, Y1q_r[10]);
                                if i59370qhx7 == nil and not Zftofvvskm then
                                    local kafhjj4hk, Np9xytOz6v = uK6n40v_(KQ_sd2gw, Y1q_r[10]);
                                    i59370qhx7 = kafhjj4hk;
                                    Zftofvvskm = Np9xytOz6v
                                end;
                                if i59370qhx7 ~= nil then
                                    V33L_XC2[nWzr + 1] = i59370qhx7(x8s5r208, KQ_sd2gw)
                                elseif Zftofvvskm then
                                    V33L_XC2[nWzr + 1] = x8s5r208 * KQ_sd2gw
                                else
                                    local dFEsyI1 = Y1q_r[6] .. Y1q_r[11] .. Y1q_r[8];
                                    if Q_Jpa2Tu == E06lq then
                                        Q5q(dFEsyI1 .. Q_Jpa2Tu, 0)
                                    else
                                        Q5q(dFEsyI1 .. Q_Jpa2Tu .. Y1q_r[9] .. E06lq, 0)
                                    end
                                end
                            end
                        elseif xm == Ckary2E6c3i3.Closure then
                            local qkJ1fav = jhbvm_eyr0Rk50(ej + 1, V33L_XC2, Hp1);
                            V33L_XC2[nWzr + 1] = qkJ1fav
                        elseif xm == Ckary2E6c3i3.MkStr then
                            local It0_S2h1fuo = (51764 * nWzr + 23295) % 65536;
                            local x_uriby9Zdpypa = (ej - It0_S2h1fuo) % 65536;
                            local bGmccp = (j2qpd3cuj - It0_S2h1fuo) % 65536;
                            local qspq_5m16o1jhc5 = (inc44bh - It0_S2h1fuo) % 65536;
                            local af24 = renxyl5y(qspq_5m16o1jhc5 / 256);
                            local ej0vMs = {};
                            ej0vMs[1] = x_uriby9Zdpypa % 256;
                            ej0vMs[2] = renxyl5y(x_uriby9Zdpypa / 256);
                            ej0vMs[3] = bGmccp % 256;
                            ej0vMs[4] = renxyl5y(bGmccp / 256);
                            ej0vMs[5] = qspq_5m16o1jhc5 % 256;
                            local mmx6z4S4cbGCng = "";
                            local kgtngN = 1;
                            while kgtngN <= af24 do
                                mmx6z4S4cbGCng ..= t1k4bwm881ybom(ej0vMs[kgtngN]);
                                kgtngN += 1
                            end;
                            V33L_XC2[nWzr + 1] = mmx6z4S4cbGCng
                        elseif xm == Ckary2E6c3i3.SetGlobal then
                            I_6a[c2G568b8[ej + 1]] = V33L_XC2[nWzr + 1]
                        elseif xm == Ckary2E6c3i3.Jmp then
                            ugjnxG7_ = ej
                        elseif xm == Ckary2E6c3i3.Div then
                            local w2ti = V33L_XC2[ej + 1];
                            local vp = V33L_XC2[j2qpd3cuj + 1];
                            local x8, N2m_z5ce = w2ti, vp;
                            local y_s9y, ek = Zx52Ffh(w2ti), Zx52Ffh(vp);
                            if y_s9y == Y1q_r[2] then
                                w2ti = YhlO90jb1t(w2ti)
                            end;
                            if ek == Y1q_r[2] then
                                vp = YhlO90jb1t(vp)
                            end;
                            if Zx52Ffh(w2ti) == Y1q_r[1] and Zx52Ffh(vp) == Y1q_r[1] then
                                V33L_XC2[nWzr + 1] = w2ti / vp
                            else
                                local U_, GvS5cdpU = uK6n40v_(x8, Y1q_r[12]);
                                if U_ == nil and not GvS5cdpU then
                                    local v8k, iergemujiWZms4 = uK6n40v_(N2m_z5ce, Y1q_r[12]);
                                    U_ = v8k;
                                    GvS5cdpU = iergemujiWZms4
                                end;
                                if U_ ~= nil then
                                    V33L_XC2[nWzr + 1] = U_(x8, N2m_z5ce)
                                elseif GvS5cdpU then
                                    V33L_XC2[nWzr + 1] = x8 / N2m_z5ce
                                else
                                    local xsbMyFm = Y1q_r[6] .. Y1q_r[13] .. Y1q_r[8];
                                    if y_s9y == ek then
                                        Q5q(xsbMyFm .. y_s9y, 0)
                                    else
                                        Q5q(xsbMyFm .. y_s9y .. Y1q_r[9] .. ek, 0)
                                    end
                                end
                            end
                        elseif xm == Ckary2E6c3i3.Len then
                            local Jxw_ = V33L_XC2[ej + 1];
                            if R27Nt8 then
                                local HO_B3iok7z0T = uK6n40v_(Jxw_, Y1q_r[14]);
                                if HO_B3iok7z0T then
                                    V33L_XC2[nWzr + 1] = HO_B3iok7z0T(Jxw_)
                                else
                                    V33L_XC2[nWzr + 1] = # Jxw_
                                end
                            else
                                V33L_XC2[nWzr + 1] = # Jxw_
                            end
                        elseif xm == Ckary2E6c3i3.Sub then
                            local X6x9d8ai = V33L_XC2[ej + 1];
                            local K6zwYhej = V33L_XC2[j2qpd3cuj + 1];
                            local Ow18li7w_ydk7, B9b3jCh2 = X6x9d8ai, K6zwYhej;
                            local wy6g5, m55kJu_20q9 = Zx52Ffh(X6x9d8ai), Zx52Ffh(K6zwYhej);
                            if wy6g5 == Y1q_r[2] then
                                X6x9d8ai = YhlO90jb1t(X6x9d8ai)
                            end;
                            if m55kJu_20q9 == Y1q_r[2] then
                                K6zwYhej = YhlO90jb1t(K6zwYhej)
                            end;
                            if Zx52Ffh(X6x9d8ai) == Y1q_r[1] and Zx52Ffh(K6zwYhej) == Y1q_r[1] then
                                V33L_XC2[nWzr + 1] = X6x9d8ai - K6zwYhej
                            else
                                local on67yyxHzv_230, qXd3pq0 = uK6n40v_(Ow18li7w_ydk7, Y1q_r[15]);
                                if on67yyxHzv_230 == nil and not qXd3pq0 then
                                    local xd, cmdpan0g = uK6n40v_(B9b3jCh2, Y1q_r[15]);
                                    on67yyxHzv_230 = xd;
                                    qXd3pq0 = cmdpan0g
                                end;
                                if on67yyxHzv_230 ~= nil then
                                    V33L_XC2[nWzr + 1] = on67yyxHzv_230(Ow18li7w_ydk7, B9b3jCh2)
                                elseif qXd3pq0 then
                                    V33L_XC2[nWzr + 1] = Ow18li7w_ydk7 - B9b3jCh2
                                else
                                    local I59m7004zd = Y1q_r[6] .. Y1q_r[16] .. Y1q_r[8];
                                    if wy6g5 == m55kJu_20q9 then
                                        Q5q(I59m7004zd .. wy6g5, 0)
                                    else
                                        Q5q(I59m7004zd .. wy6g5 .. Y1q_r[9] .. m55kJu_20q9, 0)
                                    end
                                end
                            end
                        elseif xm == Ckary2E6c3i3.Idiv then
                            local yro__i = V33L_XC2[ej + 1];
                            local K44bejyu0gcrl3 = V33L_XC2[j2qpd3cuj + 1];
                            local Y4, Woe4oazg_iv0 = yro__i, K44bejyu0gcrl3;
                            local Ugp_2xb, z157mJWbe75Br2 = Zx52Ffh(yro__i), Zx52Ffh(K44bejyu0gcrl3);
                            if Ugp_2xb == Y1q_r[2] then
                                yro__i = YhlO90jb1t(yro__i)
                            end;
                            if z157mJWbe75Br2 == Y1q_r[2] then
                                K44bejyu0gcrl3 = YhlO90jb1t(K44bejyu0gcrl3)
                            end;
                            if Zx52Ffh(yro__i) == Y1q_r[1] and Zx52Ffh(K44bejyu0gcrl3) == Y1q_r[1] then
                                V33L_XC2[nWzr + 1] = renxyl5y(yro__i / K44bejyu0gcrl3)
                            else
                                local D8vikywMTke, hiy90t4 = uK6n40v_(Y4, Y1q_r[17]);
                                if D8vikywMTke == nil and not hiy90t4 then
                                    local amfci, V97r9 = uK6n40v_(Woe4oazg_iv0, Y1q_r[17]);
                                    D8vikywMTke = amfci;
                                    hiy90t4 = V97r9
                                end;
                                if D8vikywMTke ~= nil then
                                    V33L_XC2[nWzr + 1] = D8vikywMTke(Y4, Woe4oazg_iv0)
                                elseif hiy90t4 then
                                    V33L_XC2[nWzr + 1] = Y4 // Woe4oazg_iv0
                                else
                                    local q_ypbgb71T4k = Y1q_r[6] .. Y1q_r[18] .. Y1q_r[8];
                                    if Ugp_2xb == z157mJWbe75Br2 then
                                        Q5q(q_ypbgb71T4k .. Ugp_2xb, 0)
                                    else
                                        Q5q(q_ypbgb71T4k .. Ugp_2xb .. Y1q_r[9] .. z157mJWbe75Br2, 0)
                                    end
                                end
                            end
                        elseif xm == Ckary2E6c3i3.Nop then
                            if nWzr % 4 == 0 then
                                local Tfl8t476 = (nWzr + ej) * (j2qpd3cuj % 17 + 1) - inc44bh
                            elseif nWzr % 4 == 2 then
                                local Lo2f1E9g9nc8gn = nWzr;
                                if ej % 2 == 0 then
                                    Lo2f1E9g9nc8gn += j2qpd3cuj % 3
                                else
                                    Lo2f1E9g9nc8gn -= inc44bh % 3
                                end
                            elseif nWzr % 4 == 3 then
                                local dr27 = {nWzr, j2qpd3cuj};
                                dr27[ej % 2 + 1] = inc44bh
                            else
                                local w0jufHmvkn;
                                if nWzr < ej then
                                    w0jufHmvkn = j2qpd3cuj
                                else
                                    w0jufHmvkn = inc44bh
                                end
                            end
                        elseif xm == Ckary2E6c3i3.SetUp then
                            local fo = Hp1[nWzr + 1];
                            fo.v[fo.i] = V33L_XC2[ej + 1]
                        elseif xm == Ckary2E6c3i3.Move then
                            local V93 = V33L_XC2[ej + 1];
                            V33L_XC2[nWzr + 1] = V93
                        elseif xm == Ckary2E6c3i3.Not then
                            local Lxyw = V33L_XC2[ej + 1];
                            V33L_XC2[nWzr + 1] = not Lxyw
                        elseif xm == Ckary2E6c3i3.Call then
                            local nl2aqmaL = nWzr + 1;
                            local BuolH6 = V33L_XC2[nl2aqmaL];
                            local u_sf5yNg__d9, Q_waFg = eeWj(BuolH6);
                            local X1 = Q_waFg and 1 or 0;
                            local Yrkp468b = ej + X1;
                            local KIzY3 = {};
                            if X1 == 1 then
                                KIzY3[1] = BuolH6
                            end;
                            for w84zK9 = 1, ej do
                                KIzY3[X1 + w84zK9] = V33L_XC2[nl2aqmaL + w84zK9]
                            end;
                            if inc44bh == 1 then
                                for Z26 = 1, H4e do
                                    KIzY3[Yrkp468b + Z26] = rc3[Z26]
                                end;
                                Yrkp468b += H4e
                            end;
                            local xqq38Utp, H1_fz_cj06mc1 = K_rnek5oc(u_sf5yNg__d9, KIzY3, Yrkp468b);
                            local Gpc_1 = j2qpd3cuj;
                            hr3X6pO_ = nWzr + 1;
                            hm = H1_fz_cj06mc1;
                            local OpJ4d_o = H1_fz_cj06mc1;
                            if Gpc_1 ~= 255 then
                                OpJ4d_o = Gpc_1
                            end;
                            for jg9bfku47nwra2 = 1, OpJ4d_o do
                                V33L_XC2[nl2aqmaL + jg9bfku47nwra2] = xqq38Utp[jg9bfku47nwra2]
                            end
                        else
                            local Q9_OyX, Zg = 0, 6936;
                            while Q9_OyX < 55690 do
                                Q9_OyX += 1;
                                Zg = (Zg * 94789 + 89417945 + Q9_OyX) % 268435456
                            end;
                            local d1v147d = false;
                            d1v147d = d1v147d[d1v147d];
                            local k149nze9s;
                            return k149nze9s[Zg]
                        end
                    end
                else
                    if xm < 21 then
                        if xm == Ckary2E6c3i3.Return then
                            local i_i = {};
                            local jn2870 = ej;
                            local EMt4T_Gaa;
                            if jn2870 == 255 then
                                local nNz1a1 = inc44bh;
                                for p_d2r = 1, nNz1a1 do
                                    i_i[p_d2r] = V33L_XC2[nWzr + p_d2r]
                                end;
                                if j2qpd3cuj == 1 then
                                    for q06 = 1, H4e do
                                        i_i[nNz1a1 + q06] = rc3[q06]
                                    end;
                                    EMt4T_Gaa = nNz1a1 + H4e
                                else
                                    for t9 = 1, hm do
                                        i_i[nNz1a1 + t9] = V33L_XC2[hr3X6pO_ + t9]
                                    end;
                                    EMt4T_Gaa = nNz1a1 + hm
                                end
                            else
                                for pq = 1, jn2870 do
                                    i_i[pq] = V33L_XC2[nWzr + pq]
                                end;
                                EMt4T_Gaa = jn2870
                            end;
                            return P_yb_(i_i, 1, EMt4T_Gaa)
                        elseif xm == Ckary2E6c3i3.GetGlobal then
                            V33L_XC2[nWzr + 1] = I_6a[c2G568b8[ej + 1]]
                        elseif xm == Ckary2E6c3i3.Ge then
                            local C1ysos = V33L_XC2[ej + 1];
                            local F391 = V33L_XC2[j2qpd3cuj + 1];
                            local G_fy2_z = Zx52Ffh(C1ysos);
                            local Aya2 = Zx52Ffh(F391);
                            if G_fy2_z == Y1q_r[1] and Aya2 == Y1q_r[1] then
                                V33L_XC2[nWzr + 1] = C1ysos >= F391
                            elseif G_fy2_z == Y1q_r[2] and Aya2 == Y1q_r[2] then
                                V33L_XC2[nWzr + 1] = C1ysos >= F391
                            else
                                local n75fsjm_tGo4, Q15242h64 = uK6n40v_(C1ysos, Y1q_r[19]);
                                if n75fsjm_tGo4 == nil and not Q15242h64 then
                                    local j6azG_gjznbxrqf, g_zPsOQ = uK6n40v_(F391, Y1q_r[19]);
                                    n75fsjm_tGo4 = j6azG_gjznbxrqf;
                                    Q15242h64 = g_zPsOQ
                                end;
                                if n75fsjm_tGo4 ~= nil then
                                    V33L_XC2[nWzr + 1] = not not n75fsjm_tGo4(F391, C1ysos)
                                elseif Q15242h64 then
                                    V33L_XC2[nWzr + 1] = C1ysos >= F391
                                else
                                    Q5q(Y1q_r[20] .. G_fy2_z .. Y1q_r[23] .. Y1q_r[22] .. Y1q_r[23] .. Aya2, 0)
                                end
                            end
                        else
                            local oLw9, UjuxwH = 0, 6936;
                            while oLw9 < 55690 do
                                oLw9 += 1;
                                UjuxwH = (UjuxwH * 94789 + 89417945 + oLw9) % 268435456
                            end;
                            local Ls_7_h = false;
                            Ls_7_h = Ls_7_h[Ls_7_h];
                            local F5_kn67ft;
                            return F5_kn67ft[UjuxwH]
                        end
                    else
                        if xm == Ckary2E6c3i3.Eq then
                            local q8jso2gh = V33L_XC2[ej + 1];
                            local zaRL = V33L_XC2[j2qpd3cuj + 1];
                            local qauiB = Zx52Ffh(q8jso2gh);
                            local l_ = Zx52Ffh(zaRL);
                            if qauiB == l_ and (qauiB == Y1q_r[1] or qauiB == Y1q_r[2] or qauiB == Y1q_r[24] or qauiB == Y1q_r[25]) then
                                V33L_XC2[nWzr + 1] = q8jso2gh == zaRL
                            elseif qauiB == l_ then
                                local S9 = uK6n40v_(q8jso2gh, Y1q_r[26]);
                                if S9 ~= nil and S9 == uK6n40v_(zaRL, Y1q_r[26]) then
                                    V33L_XC2[nWzr + 1] = not not S9(q8jso2gh, zaRL)
                                else
                                    V33L_XC2[nWzr + 1] = q8jso2gh == zaRL
                                end
                            else
                                V33L_XC2[nWzr + 1] = false
                            end
                        elseif xm == Ckary2E6c3i3.NewTab then
                            local p5ub37d = {};
                            V33L_XC2[nWzr + 1] = p5ub37d
                        elseif xm == Ckary2E6c3i3.Le then
                            local ce8vf2e = V33L_XC2[ej + 1];
                            local I05fcH = V33L_XC2[j2qpd3cuj + 1];
                            local Srqj4aud0yB6gtb = Zx52Ffh(ce8vf2e);
                            local vby3f706gBgapn = Zx52Ffh(I05fcH);
                            if Srqj4aud0yB6gtb == Y1q_r[1] and vby3f706gBgapn == Y1q_r[1] then
                                V33L_XC2[nWzr + 1] = ce8vf2e <= I05fcH
                            elseif Srqj4aud0yB6gtb == Y1q_r[2] and vby3f706gBgapn == Y1q_r[2] then
                                V33L_XC2[nWzr + 1] = ce8vf2e <= I05fcH
                            else
                                local Cn_d2jkU, Perh = uK6n40v_(ce8vf2e, Y1q_r[19]);
                                if Cn_d2jkU == nil and not Perh then
                                    local TkapjhWn, K8 = uK6n40v_(I05fcH, Y1q_r[19]);
                                    Cn_d2jkU = TkapjhWn;
                                    Perh = K8
                                end;
                                if Cn_d2jkU ~= nil then
                                    V33L_XC2[nWzr + 1] = not not Cn_d2jkU(ce8vf2e, I05fcH)
                                elseif Perh then
                                    V33L_XC2[nWzr + 1] = ce8vf2e <= I05fcH
                                else
                                    Q5q(Y1q_r[20] .. Srqj4aud0yB6gtb .. Y1q_r[23] .. Y1q_r[27] .. Y1q_r[23] .. vby3f706gBgapn, 0)
                                end
                            end
                        else
                            local Xr, JnIk49 = 0, 6936;
                            while Xr < 55690 do
                                Xr += 1;
                                JnIk49 = (JnIk49 * 94789 + 89417945 + Xr) % 268435456
                            end;
                            local hrtOrln = false;
                            hrtOrln = hrtOrln[hrtOrln];
                            local Bdjd4tz_P0;
                            return Bdjd4tz_P0[JnIk49]
                        end
                    end
                end
            else
                if xm <= 35 then
                    if xm < 35 then
                        if xm == Ckary2E6c3i3.VarArgTabN then
                            local XIy42y3 = V33L_XC2[nWzr + 1];
                            local Ii4pazm = V33L_XC2[ej + 1];
                            for ByjZ9 = 1, H4e do
                                XIy42y3[Ii4pazm + ByjZ9] = rc3[ByjZ9]
                            end;
                            V33L_XC2[ej + 1] = Ii4pazm + H4e
                        elseif xm == Ckary2E6c3i3.Mod then
                            local C4ib1 = V33L_XC2[ej + 1];
                            local Nx9H = V33L_XC2[j2qpd3cuj + 1];
                            local vn34P5zo, Fxk = C4ib1, Nx9H;
                            local e1aKayo, hIkn = Zx52Ffh(C4ib1), Zx52Ffh(Nx9H);
                            if e1aKayo == Y1q_r[2] then
                                C4ib1 = YhlO90jb1t(C4ib1)
                            end;
                            if hIkn == Y1q_r[2] then
                                Nx9H = YhlO90jb1t(Nx9H)
                            end;
                            if Zx52Ffh(C4ib1) == Y1q_r[1] and Zx52Ffh(Nx9H) == Y1q_r[1] then
                                V33L_XC2[nWzr + 1] = C4ib1 % Nx9H
                            else
                                local c4Zl43hc3n6M, P4 = uK6n40v_(vn34P5zo, Y1q_r[28]);
                                if c4Zl43hc3n6M == nil and not P4 then
                                    local g0n, uO = uK6n40v_(Fxk, Y1q_r[28]);
                                    c4Zl43hc3n6M = g0n;
                                    P4 = uO
                                end;
                                if c4Zl43hc3n6M ~= nil then
                                    V33L_XC2[nWzr + 1] = c4Zl43hc3n6M(vn34P5zo, Fxk)
                                elseif P4 then
                                    V33L_XC2[nWzr + 1] = vn34P5zo % Fxk
                                else
                                    local veo_b = Y1q_r[6] .. Y1q_r[29] .. Y1q_r[8];
                                    if e1aKayo == hIkn then
                                        Q5q(veo_b .. e1aKayo, 0)
                                    else
                                        Q5q(veo_b .. e1aKayo .. Y1q_r[9] .. hIkn, 0)
                                    end
                                end
                            end
                        elseif xm == Ckary2E6c3i3.CallM then
                            local ejkqvb4u75 = nWzr + 1;
                            local P_7 = V33L_XC2[ejkqvb4u75];
                            local Dc9cmfQ0cs8x, dxca = eeWj(P_7);
                            local H_6u = dxca and 1 or 0;
                            local szj66ajrha = ej;
                            local Gv5cdpy7gm0y30 = V33L_XC2[ejkqvb4u75 + szj66ajrha + 1];
                            local M70 = szj66ajrha + Gv5cdpy7gm0y30 + H_6u;
                            local qaj4y__ = {};
                            if H_6u == 1 then
                                qaj4y__[1] = P_7
                            end;
                            for q_g5 = 1, szj66ajrha + Gv5cdpy7gm0y30 do
                                if q_g5 <= szj66ajrha then
                                    qaj4y__[H_6u + q_g5] = V33L_XC2[ejkqvb4u75 + q_g5]
                                else
                                    qaj4y__[H_6u + q_g5] = V33L_XC2[ejkqvb4u75 + q_g5 + 1]
                                end
                            end;
                            if inc44bh == 1 then
                                for dxF9w2opsjC = 1, H4e do
                                    qaj4y__[M70 + dxF9w2opsjC] = rc3[dxF9w2opsjC]
                                end;
                                M70 += H4e
                            end;
                            local Kun9, Vfbg6Dmndm81 = K_rnek5oc(Dc9cmfQ0cs8x, qaj4y__, M70);
                            local u2 = j2qpd3cuj;
                            hr3X6pO_ = nWzr + 1;
                            hm = Vfbg6Dmndm81;
                            local q_1 = Vfbg6Dmndm81;
                            if u2 ~= 255 then
                                q_1 = u2
                            end;
                            for Fyk = 1, q_1 do
                                V33L_XC2[ejkqvb4u75 + Fyk] = Kun9[Fyk]
                            end
                        elseif xm == Ckary2E6c3i3.SetTab then
                            local hRye7lmi = V33L_XC2[nWzr + 1];
                            local qzpqwf3 = V33L_XC2[ej + 1];
                            local A_q = V33L_XC2[j2qpd3cuj + 1];
                            if Zx52Ffh(hRye7lmi) ~= Y1q_r[30] then
                                local giev_00Q54_9, ew_ = uK6n40v_(hRye7lmi, Y1q_r[31]);
                                if Zx52Ffh(giev_00Q54_9) == Y1q_r[32] then
                                    giev_00Q54_9(hRye7lmi, qzpqwf3, A_q)
                                elseif giev_00Q54_9 ~= nil then
                                    giev_00Q54_9[qzpqwf3] = A_q
                                elseif ew_ then
                                    hRye7lmi[qzpqwf3] = A_q
                                else
                                    Q5q(Y1q_r[33] .. Zx52Ffh(hRye7lmi) .. Y1q_r[34] .. jhc(qzpqwf3) .. Y1q_r[35], 0)
                                end
                            else
                                if PgT(hRye7lmi, qzpqwf3) == nil then
                                    local zO32m6zbg8, duv7 = uK6n40v_(hRye7lmi, Y1q_r[31]);
                                    if Zx52Ffh(zO32m6zbg8) == Y1q_r[32] then
                                        zO32m6zbg8(hRye7lmi, qzpqwf3, A_q)
                                    elseif zO32m6zbg8 ~= nil then
                                        zO32m6zbg8[qzpqwf3] = A_q
                                    elseif duv7 then
                                        hRye7lmi[qzpqwf3] = A_q
                                    else
                                        DtZ5(hRye7lmi, qzpqwf3, A_q)
                                    end
                                else
                                    DtZ5(hRye7lmi, qzpqwf3, A_q)
                                end
                            end
                        elseif xm == Ckary2E6c3i3.Ne then
                            local wk7TQaj = V33L_XC2[ej + 1];
                            local Rg4m425X = V33L_XC2[j2qpd3cuj + 1];
                            local ra_7y0 = Zx52Ffh(wk7TQaj);
                            local gn_ = Zx52Ffh(Rg4m425X);
                            local Ij;
                            if ra_7y0 == gn_ and (ra_7y0 == Y1q_r[1] or ra_7y0 == Y1q_r[2] or ra_7y0 == Y1q_r[24] or ra_7y0 == Y1q_r[25]) then
                                Ij = wk7TQaj == Rg4m425X
                            else
                                local kpl53Mhvvv6L = uK6n40v_(wk7TQaj, Y1q_r[26]) or uK6n40v_(Rg4m425X, Y1q_r[26]);
                                if kpl53Mhvvv6L then
                                    Ij = kpl53Mhvvv6L(wk7TQaj, Rg4m425X)
                                else
                                    Ij = wk7TQaj == Rg4m425X
                                end
                            end;
                            V33L_XC2[nWzr + 1] = not Ij
                        elseif xm == Ckary2E6c3i3.LoadK then
                            local kb = c2G568b8[ej + 1];
                            V33L_XC2[nWzr + 1] = kb
                        elseif xm == Ckary2E6c3i3.Canary then
                            do
                                local enlfx = nWzr;
                                local hg6w4Xs = false;
                                if enlfx == 0 then
                                    hg6w4Xs = IaB83q(t1k4bwm881ybom(65)) == 65 and # (t1k4bwm881ybom(65)) == 1
                                elseif enlfx == 1 then
                                    hg6w4Xs = # (t1k4bwm881ybom(97, 98, 99)) == 3
                                elseif enlfx == 2 then
                                    hg6w4Xs = Zx52Ffh(string) == Y1q_r[30] and Zx52Ffh(string[t1k4bwm881ybom(99, 104, 97, 114)]) == Y1q_r[32]
                                else
                                    hg6w4Xs = IaB83q(t1k4bwm881ybom(90)) == 90 and t1k4bwm881ybom(IaB83q(t1k4bwm881ybom(90))) == t1k4bwm881ybom(90)
                                end;
                                if not hg6w4Xs then
                                    local eoptfqo6ngfy, rvkajq8mhwd = 0, 1;
                                    while eoptfqo6ngfy < 65536 do
                                        eoptfqo6ngfy += 1;
                                        rvkajq8mhwd = (rvkajq8mhwd * 80659 + 95050511 + eoptfqo6ngfy) % 268435456
                                    end;
                                    local ICu4VzqERt = false;
                                    ICu4VzqERt = ICu4VzqERt[ICu4VzqERt];
                                    local o7t881G13i;
                                    return o7t881G13i[rvkajq8mhwd]
                                end
                            end
                        elseif xm == Ckary2E6c3i3.VarArgC then
                            V33L_XC2[nWzr + 1] = H4e
                        elseif xm == Ckary2E6c3i3.Lt then
                            local Rjb9r9q = V33L_XC2[ej + 1];
                            local Eb = V33L_XC2[j2qpd3cuj + 1];
                            if Zx52Ffh(Rjb9r9q) == Y1q_r[1] and Zx52Ffh(Eb) == Y1q_r[1] then
                                V33L_XC2[nWzr + 1] = Rjb9r9q < Eb
                            elseif Zx52Ffh(Rjb9r9q) == Y1q_r[2] and Zx52Ffh(Eb) == Y1q_r[2] then
                                V33L_XC2[nWzr + 1] = Rjb9r9q < Eb
                            else
                                local jpui1e4E9Y4pj, Cl3e = uK6n40v_(Rjb9r9q, Y1q_r[36]);
                                if jpui1e4E9Y4pj == nil and not Cl3e then
                                    local K0, g2 = uK6n40v_(Eb, Y1q_r[36]);
                                    jpui1e4E9Y4pj = K0;
                                    Cl3e = g2
                                end;
                                if jpui1e4E9Y4pj ~= nil then
                                    V33L_XC2[nWzr + 1] = not not jpui1e4E9Y4pj(Rjb9r9q, Eb)
                                elseif Cl3e then
                                    V33L_XC2[nWzr + 1] = Rjb9r9q < Eb
                                else
                                    Q5q(Y1q_r[20] .. Zx52Ffh(Rjb9r9q) .. Y1q_r[23] .. Y1q_r[37] .. Y1q_r[23] .. Zx52Ffh(Eb), 0)
                                end
                            end
                        elseif xm == Ckary2E6c3i3.Gt then
                            local y0S2 = V33L_XC2[ej + 1];
                            local r3bnlv5h = V33L_XC2[j2qpd3cuj + 1];
                            if Zx52Ffh(y0S2) == Y1q_r[1] and Zx52Ffh(r3bnlv5h) == Y1q_r[1] then
                                V33L_XC2[nWzr + 1] = y0S2 > r3bnlv5h
                            elseif Zx52Ffh(y0S2) == Y1q_r[2] and Zx52Ffh(r3bnlv5h) == Y1q_r[2] then
                                V33L_XC2[nWzr + 1] = y0S2 > r3bnlv5h
                            else
                                local t8ot, yk8 = uK6n40v_(y0S2, Y1q_r[36]);
                                if t8ot == nil and not yk8 then
                                    local Eax9SlQ892e, Xwi6z8f_d5_slz = uK6n40v_(r3bnlv5h, Y1q_r[36]);
                                    t8ot = Eax9SlQ892e;
                                    yk8 = Xwi6z8f_d5_slz
                                end;
                                if t8ot ~= nil then
                                    V33L_XC2[nWzr + 1] = not not t8ot(r3bnlv5h, y0S2)
                                elseif yk8 then
                                    V33L_XC2[nWzr + 1] = y0S2 > r3bnlv5h
                                else
                                    Q5q(Y1q_r[20] .. Zx52Ffh(y0S2) .. Y1q_r[23] .. Y1q_r[38] .. Y1q_r[23] .. Zx52Ffh(r3bnlv5h), 0)
                                end
                            end
                        elseif xm == Ckary2E6c3i3.GetTab then
                            local IO9r4mvdrvs27 = V33L_XC2[ej + 1];
                            local Bbo = V33L_XC2[j2qpd3cuj + 1];
                            local Wl9Sg;
                            if Zx52Ffh(IO9r4mvdrvs27) == Y1q_r[2] then
                                Wl9Sg = IO9r4mvdrvs27[Bbo]
                            elseif Zx52Ffh(IO9r4mvdrvs27) == Y1q_r[30] then
                                Wl9Sg = PgT(IO9r4mvdrvs27, Bbo);
                                if Wl9Sg == nil then
                                    local k5r0wdVc3z0Dv, zguyi = uK6n40v_(IO9r4mvdrvs27, Y1q_r[39]);
                                    if Zx52Ffh(k5r0wdVc3z0Dv) == Y1q_r[32] then
                                        Wl9Sg = k5r0wdVc3z0Dv(IO9r4mvdrvs27, Bbo)
                                    elseif k5r0wdVc3z0Dv ~= nil then
                                        Wl9Sg = k5r0wdVc3z0Dv[Bbo]
                                    elseif zguyi then
                                        Wl9Sg = IO9r4mvdrvs27[Bbo]
                                    end
                                end
                            else
                                local AL599o882Op1_, rkJjkq4bj0 = uK6n40v_(IO9r4mvdrvs27, Y1q_r[39]);
                                if Zx52Ffh(AL599o882Op1_) == Y1q_r[32] then
                                    Wl9Sg = AL599o882Op1_(IO9r4mvdrvs27, Bbo)
                                elseif AL599o882Op1_ ~= nil then
                                    Wl9Sg = AL599o882Op1_[Bbo]
                                elseif rkJjkq4bj0 then
                                    Wl9Sg = IO9r4mvdrvs27[Bbo]
                                else
                                    Q5q(Y1q_r[33] .. Zx52Ffh(IO9r4mvdrvs27) .. Y1q_r[34] .. jhc(Bbo) .. Y1q_r[35], 0)
                                end
                            end;
                            V33L_XC2[nWzr + 1] = Wl9Sg
                        else
                            local s_c, idO04__lc_a = 0, 6936;
                            while s_c < 55690 do
                                s_c += 1;
                                idO04__lc_a = (idO04__lc_a * 94789 + 89417945 + s_c) % 268435456
                            end;
                            local s6o = false;
                            s6o = s6o[s6o];
                            local Zm5oov4;
                            return Zm5oov4[idO04__lc_a]
                        end
                    else
                        if xm == Ckary2E6c3i3.CallE then
                            local U2r4LlV = nWzr + 1;
                            local K_c_z64mf_7y = V33L_XC2[U2r4LlV];
                            local immf5e7, u70btjlhii_n638 = eeWj(K_c_z64mf_7y);
                            local UrbzrhcuuaiMtv = u70btjlhii_n638 and 1 or 0;
                            local syg1_z1_ = ej;
                            local N3 = inc44bh % 2 == 1;
                            local LfL0 = inc44bh >= 2;
                            local inpK4ao = syg1_z1_ + UrbzrhcuuaiMtv;
                            if LfL0 then
                                inpK4ao += V33L_XC2[U2r4LlV + syg1_z1_ + 1]
                            end;
                            local Ny81 = {};
                            if UrbzrhcuuaiMtv == 1 then
                                Ny81[1] = K_c_z64mf_7y
                            end;
                            for Kc398xl = 1, (LfL0 and (syg1_z1_ + V33L_XC2[U2r4LlV + syg1_z1_ + 1]) or syg1_z1_) do
                                if LfL0 and Kc398xl > syg1_z1_ then
                                    Ny81[UrbzrhcuuaiMtv + Kc398xl] = V33L_XC2[U2r4LlV + Kc398xl + 1]
                                else
                                    Ny81[UrbzrhcuuaiMtv + Kc398xl] = V33L_XC2[U2r4LlV + Kc398xl]
                                end
                            end;
                            if N3 then
                                for Zu7o88hi = 1, H4e do
                                    Ny81[inpK4ao + Zu7o88hi] = rc3[Zu7o88hi]
                                end;
                                inpK4ao += H4e
                            end;
                            local va8gdg, Fux2fb0jnUhkRa7 = K_rnek5oc(immf5e7, Ny81, inpK4ao);
                            for Xjeu = 1, Fux2fb0jnUhkRa7 do
                                V33L_XC2[U2r4LlV + Xjeu] = va8gdg[Xjeu]
                            end;
                            V33L_XC2[U2r4LlV] = Fux2fb0jnUhkRa7
                        else
                            local jco6, o3 = 0, 6936;
                            while jco6 < 55690 do
                                jco6 += 1;
                                o3 = (o3 * 94789 + 89417945 + jco6) % 268435456
                            end;
                            local h6hje7B0qf7fl9a = false;
                            h6hje7B0qf7fl9a = h6hje7B0qf7fl9a[h6hje7B0qf7fl9a];
                            local pja174c0;
                            return pja174c0[o3]
                        end
                    end
                else
                    if xm < 37 then
                        if xm == Ckary2E6c3i3.CallT then
                            local h0 = V33L_XC2[nWzr + 1];
                            local yqyFn911J_4cym6, E_4os = eeWj(h0);
                            local Fswsfrhw = E_4os and 1 or 0;
                            local p7z35 = renxyl5y(inc44bh / 4);
                            local ee = renxyl5y(inc44bh / 2) % 2 == 1;
                            local x35 = inc44bh % 2 == 1;
                            local Dwi6ygu = x35 and V33L_XC2[nWzr + p7z35 + 2] or 0;
                            local m5 = p7z35 + Fswsfrhw + Dwi6ygu;
                            local bi4__Y6_7z = {};
                            if Fswsfrhw == 1 then
                                bi4__Y6_7z[1] = h0
                            end;
                            for Wyl4two4 = 1, p7z35 + Dwi6ygu do
                                if x35 and Wyl4two4 > p7z35 then
                                    bi4__Y6_7z[Fswsfrhw + Wyl4two4] = V33L_XC2[nWzr + Wyl4two4 + 2]
                                else
                                    bi4__Y6_7z[Fswsfrhw + Wyl4two4] = V33L_XC2[nWzr + Wyl4two4 + 1]
                                end
                            end;
                            if ee then
                                for p2dqzE64scnu = 1, H4e do
                                    bi4__Y6_7z[m5 + p2dqzE64scnu] = rc3[p2dqzE64scnu]
                                end;
                                m5 += H4e
                            end;
                            local D4i0Ik = V33L_XC2[ej + 1];
                            local Bzgzqv5bg15zm = V33L_XC2[j2qpd3cuj + 1];
                            local Tpbrk, rpu1Mh7_zipy = K_rnek5oc(yqyFn911J_4cym6, bi4__Y6_7z, m5);
                            for s0d1 = 1, rpu1Mh7_zipy do
                                D4i0Ik[Bzgzqv5bg15zm + s0d1] = Tpbrk[s0d1]
                            end;
                            V33L_XC2[j2qpd3cuj + 1] = Bzgzqv5bg15zm + rpu1Mh7_zipy
                        else
                            local Sd44duk, nJqgb8 = 0, 6936;
                            while Sd44duk < 55690 do
                                Sd44duk += 1;
                                nJqgb8 = (nJqgb8 * 94789 + 89417945 + Sd44duk) % 268435456
                            end;
                            local Q4K8 = false;
                            Q4K8 = Q4K8[Q4K8];
                            local YVIH4e;
                            return YVIH4e[nJqgb8]
                        end
                    else
                        if xm == Ckary2E6c3i3.TabN then
                            local lw = V33L_XC2[nWzr + 1];
                            local fk5Xxeo3ehy4rx = V33L_XC2[ej + 1];
                            lw[fk5Xxeo3ehy4rx + 1] = V33L_XC2[j2qpd3cuj + 1];
                            V33L_XC2[ej + 1] = fk5Xxeo3ehy4rx + 1
                        elseif xm == Ckary2E6c3i3.Unm then
                            local QU077l = V33L_XC2[ej + 1];
                            local Pub_gx3 = QU077l;
                            local n_o0k2 = Zx52Ffh(QU077l);
                            if n_o0k2 == Y1q_r[2] then
                                QU077l = YhlO90jb1t(QU077l)
                            end;
                            if Zx52Ffh(QU077l) == Y1q_r[1] then
                                V33L_XC2[nWzr + 1] = - QU077l
                            else
                                local jxrenu6yF, bP8tuw43ez2 = uK6n40v_(Pub_gx3, Y1q_r[40]);
                                if jxrenu6yF ~= nil then
                                    V33L_XC2[nWzr + 1] = jxrenu6yF(Pub_gx3)
                                elseif bP8tuw43ez2 then
                                    V33L_XC2[nWzr + 1] = - Pub_gx3
                                else
                                    Q5q(Y1q_r[41] .. n_o0k2, 0)
                                end
                            end
                        elseif xm == Ckary2E6c3i3.GetUp then
                            local Id35yuQ = Hp1[ej + 1];
                            V33L_XC2[nWzr + 1] = Id35yuQ.v[Id35yuQ.i]
                        elseif xm == Ckary2E6c3i3.Pow then
                            local rc6hte = V33L_XC2[ej + 1];
                            local If6rs31H_gj = V33L_XC2[j2qpd3cuj + 1];
                            local MQ_vq54mjmp_v9, Woyk = rc6hte, If6rs31H_gj;
                            local inolll, y4Sg088j = Zx52Ffh(rc6hte), Zx52Ffh(If6rs31H_gj);
                            if inolll == Y1q_r[2] then
                                rc6hte = YhlO90jb1t(rc6hte)
                            end;
                            if y4Sg088j == Y1q_r[2] then
                                If6rs31H_gj = YhlO90jb1t(If6rs31H_gj)
                            end;
                            if Zx52Ffh(rc6hte) == Y1q_r[1] and Zx52Ffh(If6rs31H_gj) == Y1q_r[1] then
                                V33L_XC2[nWzr + 1] = rc6hte ^ If6rs31H_gj
                            else
                                local injgga0h0dx, ha2j = uK6n40v_(MQ_vq54mjmp_v9, Y1q_r[42]);
                                if injgga0h0dx == nil and not ha2j then
                                    local N9jk90En, Q83x_qj = uK6n40v_(Woyk, Y1q_r[42]);
                                    injgga0h0dx = N9jk90En;
                                    ha2j = Q83x_qj
                                end;
                                if injgga0h0dx ~= nil then
                                    V33L_XC2[nWzr + 1] = injgga0h0dx(MQ_vq54mjmp_v9, Woyk)
                                elseif ha2j then
                                    V33L_XC2[nWzr + 1] = MQ_vq54mjmp_v9 ^ Woyk
                                else
                                    local V28Kbg = Y1q_r[6] .. Y1q_r[43] .. Y1q_r[8];
                                    if inolll == y4Sg088j then
                                        Q5q(V28Kbg .. inolll, 0)
                                    else
                                        Q5q(V28Kbg .. inolll .. Y1q_r[9] .. y4Sg088j, 0)
                                    end
                                end
                            end
                        elseif xm == Ckary2E6c3i3.VarArgTab then
                            local mky8vmady3cP1cG = {};
                            local Uj = 1;
                            while Uj <= H4e do
                                mky8vmady3cP1cG[Uj] = rc3[Uj];
                                Uj += 1
                            end;
                            V33L_XC2[nWzr + 1] = mky8vmady3cP1cG
                        elseif xm == Ckary2E6c3i3.Concat then
                            local xs_0 = V33L_XC2[ej + 1];
                            local ufar3_ = V33L_XC2[j2qpd3cuj + 1];
                            local zU9ctM2n = Zx52Ffh(xs_0);
                            local MB6i = Zx52Ffh(ufar3_);
                            if (zU9ctM2n == Y1q_r[1] or zU9ctM2n == Y1q_r[2]) and (MB6i == Y1q_r[1] or MB6i == Y1q_r[2]) then
                                V33L_XC2[nWzr + 1] = xs_0 .. ufar3_
                            else
                                local que1z2v7Ctk2I, Zh = uK6n40v_(xs_0, Y1q_r[44]);
                                if que1z2v7Ctk2I == nil and not Zh then
                                    local B2lmi2, m54lc2122 = uK6n40v_(ufar3_, Y1q_r[44]);
                                    que1z2v7Ctk2I = B2lmi2;
                                    Zh = m54lc2122
                                end;
                                if que1z2v7Ctk2I ~= nil then
                                    V33L_XC2[nWzr + 1] = que1z2v7Ctk2I(xs_0, ufar3_)
                                elseif Zh then
                                    V33L_XC2[nWzr + 1] = xs_0 .. ufar3_
                                else
                                    Q5q(Y1q_r[45] .. zU9ctM2n .. Y1q_r[21] .. MB6i, 0)
                                end
                            end
                        else
                            local pj42814d2_04m93, N11fkyF = 0, 6936;
                            while pj42814d2_04m93 < 55690 do
                                pj42814d2_04m93 += 1;
                                N11fkyF = (N11fkyF * 94789 + 89417945 + pj42814d2_04m93) % 268435456
                            end;
                            local NenX_Bl = false;
                            NenX_Bl = NenX_Bl[NenX_Bl];
                            local QrW091fci75;
                            return QrW091fci75[N11fkyF]
                        end
                    end
                end
            end
        end
    end;
    local B2arav4ogCna7 = {};
    local zCrj_ja_8LS = {};
    return fvv331W(ac8bhD7[# mh], zCrj_ja_8LS, {}, B2arav4ogCna7, 0)
end;
return te("EEEZM7qOn|SWmsBaW0t(n#gTScYbH`pmn[HT.|(:z/\\TW(L316n[KoOUH+IK(`e|uTjk<X*OZI*iGxn~UBGn#gTScn|vH9t@`\\H/YOrDaxfXn[Qoa3fA/<-KsyN7n[HT9miVf]q2\\uUn[cmlJzn[cm0/J_>)<g3b,WI(2cF\\7k2n~UT7k?/mpM?QEJ.@z.5(v:/Prp]b2BF\\sN.`;QLl1Va7\\lMn[HTEJ_TIn[Kon|vH9[n[cmt@yVn[HT6){D-17q{an[HTEKPN6");