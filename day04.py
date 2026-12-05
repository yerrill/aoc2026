from pathlib import Path

CHAR_SET = {"r", "o", "y", "g", "b", "v"}

puzzle_input = list(
    filter(
        lambda x: len(x) > 0,
        Path("input/day04.txt").read_text(encoding="utf-8").split("\n"),
    )
)

print(puzzle_input)


def test_subsequence(text: list[str]) -> int:
    uniques = len(set(text).intersection(CHAR_SET))

    best = -1

    for length in range(max(1, uniques), len(text) + 1):
        counter = 0
        pattern = ["?" for _ in range(length + 1)]
        flag = True

        for ch in text:
            if pattern[counter] == "?":
                pattern[counter] = ch
            elif ch != "?" and pattern[counter] != ch:
                flag = False
                break
            else:
                pass

            counter = (counter + 1) % length

        if flag:
            best = length
            break

    return best


undefined = 0
total = 0

for code in puzzle_input:
    result = test_subsequence(list(code))
    if result > 0:
        total += result
    else:
        undefined += 1
        print(code)

print(f"Part 1: {total} -- undefined cases: {undefined}")

part_2_input = "".join(puzzle_input)
total_2 = test_subsequence(list(part_2_input))

print(f"Part 2: {total_2}")
