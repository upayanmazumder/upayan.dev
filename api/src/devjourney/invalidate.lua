-- Drops the shared contents after one authenticated push. A repeat of a delivery already seen in
-- the window changes nothing: contents fetched since the first copy must survive a redelivery.
-- KEYS: 1 cached bodies, 2 cache metadata, 3 cache insertion order, 4 fetch lease, 5 deliveries
-- ARGV: 1 delivery digest, 2 invalidation window ms, 3 max recorded deliveries
-- Only contents and the current lease are dropped. Budget, cooldown, the fencing sequence and the
-- recorded deliveries live outside the cache and survive, so a fenced-out owner cannot repopulate
-- what this call invalidated. Every touched key is one of these five; nothing is scanned.
local clock = redis.call('TIME')
local now = tonumber(clock[1]) * 1000 + math.floor(tonumber(clock[2]) / 1000)
local window = tonumber(ARGV[2])

redis.call('ZREMRANGEBYSCORE', KEYS[5], '-inf', now - window)
if redis.call('ZSCORE', KEYS[5], ARGV[1]) then
  return 0
end

redis.call('ZADD', KEYS[5], now, ARGV[1])
local recorded = redis.call('ZCARD', KEYS[5])
local limit = tonumber(ARGV[3])
if recorded > limit then
  redis.call('ZREMRANGEBYRANK', KEYS[5], 0, recorded - limit - 1)
end
redis.call('PEXPIRE', KEYS[5], ARGV[2])

redis.call('DEL', KEYS[1], KEYS[2], KEYS[3], KEYS[4])
return 1
