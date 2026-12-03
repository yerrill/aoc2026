from pathlib import Path

puzzle_input = Path("input/day02.txt").read_text(encoding="utf-8").replace("\n", "")
# puzzle_input = "vrvbvg"

sequence = ["r", "o", "y", "g", "b", "v"]
order = len(sequence)


def distance_2(p):
    i = sequence.index(p[0])
    j = sequence.index(p[1])

    if i == j:
        return order

    if i < j:
        return j - i

    return order - i + j


def score(text):
    pairs = lambda text: list(zip(list(text), list(text)[1:]))
    return sum(map(distance_2, pairs(text)))


def reorganize(text):
    frequency = [0 for _ in range(order)]
    for i in list(text):
        frequency[sequence.index(i)] += 1

    new_text = ""
    i = 0
    while i > -order:
        new_text += sequence[i] * frequency[i]
        i -= 1

    return new_text


def pre(text):
    return "r" + text


print(f"Part 1: {score(pre(puzzle_input))}")
print(f"Part 2: {score(pre(reorganize(puzzle_input)))}")
