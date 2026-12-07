-- Atomically answers a DevJourney read from the shared coordinator, or reserves its GitHub call.
-- KEYS: 1 cached bodies, 2 cache metadata, 3 cache insertion order, 4 cooldown, 5 rolling calls,
--       6 fetch lease, 7 fencing sequence
-- ARGV: 1 path, 2 hourly budget, 3 budget window ms, 4 lease ms, 5 '1' to reserve, else peek
-- Returns {kind, a, b, body}: 0 cached {status, retry ms or -1, body}; 1 cooldown {remaining ms};
-- 2 budget spent {retry ms}; 3 pending (peek, or another replica holds the lease);
-- 4 reserved {fencing token}.
local clock = redis.call('TIME')
local now = tonumber(clock[1]) * 1000 + math.floor(tonumber(clock[2]) / 1000)

local meta = redis.call('HGET', KEYS[2], ARGV[1])
if meta then
  local status, retry, expires = string.match(meta, '^(%d+) (%-?%d+) (%d+)$')
  local body = redis.call('HGET', KEYS[1], ARGV[1])
  if status and body and tonumber(expires) > now then
    return {0, status, retry, body}
  end
end

local cooldown = redis.call('PTTL', KEYS[4])
if cooldown > 0 then
  return {1, cooldown, 0, ''}
end

local window = tonumber(ARGV[3])
redis.call('ZREMRANGEBYSCORE', KEYS[5], '-inf', now - window)
if redis.call('ZCARD', KEYS[5]) >= tonumber(ARGV[2]) then
  local oldest = tonumber(redis.call('ZRANGE', KEYS[5], 0, 0, 'WITHSCORES')[2]) or now
  return {2, math.max(1, oldest + window - now), 0, ''}
end

if ARGV[5] ~= '1' or redis.call('EXISTS', KEYS[6]) == 1 then
  return {3, 0, 0, ''}
end

-- The reservation is the attempted GitHub call: cancellation or a crash never refunds it.
local token = redis.call('INCR', KEYS[7])
redis.call('PEXPIRE', KEYS[7], ARGV[3])
redis.call('ZADD', KEYS[5], now, token .. ':' .. now)
redis.call('PEXPIRE', KEYS[5], ARGV[3])
redis.call('SET', KEYS[6], token, 'PX', ARGV[4])
return {4, token, 0, ''}
