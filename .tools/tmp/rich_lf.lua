
local t = {}
local mt = { __add = function(a, b) return {v = a.v + b.v} end,
             __index = function(_, k) return "miss:" .. k end }
local a = setmetatable({v = 40}, mt)
local b = a + setmetatable({v = 2}, mt)
print(b.v, a.nope)
local co = coroutine.create(function(x) local y = coroutine.yield(x + 1) return y * 2 end)
local ok1, r1 = coroutine.resume(co, 10)
local ok2, r2 = coroutine.resume(co, 21)
print(ok1, r1, ok2, r2)
local parts = {}
for i = 1, 5 do parts[i] = string.rep("ab", i) end
print(table.concat(parts, "-"), string.sub("hello world", 7), #parts)
print(math.floor(9.7), math.max(3, 9), type(t), type(print), type(nil))
local pok, perr = pcall(function() error("user boom") end)
print(pok, perr ~= nil)
for k, v in pairs({x = 1}) do print(k, v) end
