from pathlib import Path
import math

UPPER_BOUND = 1000

puzzle_input = Path("input/day01.txt").read_text(encoding="utf-8")
values = list(
    map(lambda t: int(t), filter(lambda l: len(l) > 0, puzzle_input.split("\n")))
)

cache = [0 for _ in range(UPPER_BOUND)]

for v in values:
    cache[v] += 1

sorted = [(k, v) for k, v in enumerate(cache) if v > 0]
sorted.sort(key=lambda kv: kv[1], reverse=True)

print(f"Part 1: {math.prod(map(lambda kv: kv[0], sorted[0:3]))}")
print(f"Part 2: {math.prod(map(lambda kv: kv[0], sorted[-3:]))}")
