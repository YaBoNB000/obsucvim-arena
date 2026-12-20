
local a = "USER_LITERAL_SENTINEL_A7F3"
local b = [[LONG_LITERAL_SENTINEL_B91C
second line here]]
local t = { TABLE_KEY_SENTINEL_C42D = 7 }
t[a] = 1
local function mk()
  return function() return "NESTED_LITERAL_SENTINEL_D610" end
end
local bin = "\0\1\2\254\255BIN"
print(a, #b, t.TABLE_KEY_SENTINEL_C42D, t[a], mk()(), #bin, string.byte(bin, 7))
