-- Records a completed DevJourney fetch. Returns 1 if cached, 0 if the caller no longer owns the
-- lease (it expired, or the next owner already published); a fenced-out result is not cached.
-- KEYS: 1 cached bodies, 2 cache metadata, 3 cache insertion order, 4 cooldown, 5 fetch lease
-- ARGV: 1 path, 2 fencing token, 3 status, 4 retry ms or -1, 5 entry ttl ms, 6 cooldown ms or 0,
--       7 body, 8 max entries, 9 max body bytes, 10 longest entry ttl ms
-- A cooldown only ever lengthens, even when reported by a fenced-out owner: GitHub throttling is
-- real whoever observed it. Budget, cooldown and lease keys live outside the cache and are never
-- evicted to make room for contents.
if tonumber(ARGV[6]) > 0 and redis.call('PTTL', KEYS[4]) < tonumber(ARGV[6]) then
  redis.call('SET', KEYS[4], '1', 'PX', ARGV[6])
end
if redis.call('GET', KEYS[5]) ~= ARGV[2] then
  return 0
end

local clock = redis.call('TIME')
local now = tonumber(clock[1]) * 1000 + math.floor(tonumber(clock[2]) / 1000)
local function drop(path)
  redis.call('HDEL', KEYS[1], path)
  redis.call('HDEL', KEYS[2], path)
  redis.call('ZREM', KEYS[3], path)
end

local entries = redis.call('HGETALL', KEYS[2])
for i = 1, #entries, 2 do
  local expires = tonumber(string.match(entries[i + 1], '(%d+)$'))
  if entries[i] == ARGV[1] or not expires or expires <= now then
    drop(entries[i])
  end
end

local bytes = 0
for _, path in ipairs(redis.call('ZRANGE', KEYS[3], 0, -1)) do
  bytes = bytes + redis.call('HSTRLEN', KEYS[1], path)
end
local size = string.len(ARGV[7])
while redis.call('ZCARD', KEYS[3]) >= tonumber(ARGV[8]) or bytes + size > tonumber(ARGV[9]) do
  local oldest = redis.call('ZRANGE', KEYS[3], 0, 0)[1]
  if not oldest then
    break
  end
  bytes = bytes - redis.call('HSTRLEN', KEYS[1], oldest)
  drop(oldest)
end

-- Strictly increasing insertion order, even for several writes in one millisecond.
local newest = tonumber(redis.call('ZRANGE', KEYS[3], -1, -1, 'WITHSCORES')[2]) or 0
redis.call('HSET', KEYS[1], ARGV[1], ARGV[7])
redis.call('HSET', KEYS[2], ARGV[1], ARGV[3] .. ' ' .. ARGV[4] .. ' ' .. (now + tonumber(ARGV[5])))
redis.call('ZADD', KEYS[3], math.max(now, newest + 1), ARGV[1])
-- No entry outlives the newest one's longest possible ttl, so idle caches disappear entirely.
for i = 1, 3 do
  redis.call('PEXPIRE', KEYS[i], ARGV[10])
end
redis.call('DEL', KEYS[5])
return 1
