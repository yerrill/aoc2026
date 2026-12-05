from pathlib import Path

puzzle_input = list(
    map(
        lambda l: list(l),
        filter(
            lambda l: len(l) > 0,
            Path("input/day03.txt").read_text(encoding="utf-8").split("\n"),
        ),
    )
)


def is_tree(i, j):
    return (
        0 <= i < len(puzzle_input)
        and 0 <= j < len(puzzle_input[i])
        and puzzle_input[i][j] == "#"
    )


def is_square(i, j, s):
    return (
        is_tree(i, j)
        and is_tree(i, j + s)
        and is_tree(i + s, j)
        and is_tree(i + s, j + s)
    )


def scan_line(i, j):
    square_count = 0

    for js in range(j + 1, len(puzzle_input[i])):
        if is_tree(i, j):
            if is_square(i, j, js - j):
                square_count += 1

    return square_count


def is_diagonal(a, b):
    s = a[0] + b[0], a[1] + b[1]
    d = b[0] - a[0], b[1] - a[1]

    if (s[0] + s[1]) % 2 != 0:
        return False

    c = ((s[0] - d[1]) // 2, (s[1] + d[0]) // 2)
    d = ((s[0] + d[1]) // 2, (s[1] - d[0]) // 2)
    return (
        is_tree(a[0], a[1])
        and is_tree(b[0], b[1])
        and is_tree(c[0], c[1])
        and is_tree(d[0], d[1])
    )


def scan_diagonal(i, j):
    diagonal_count = 0

    for xi in range(i + 1, len(puzzle_input)):
        for xj in range(j, len(puzzle_input[xi])):
            if is_diagonal((i, j), (xi, xj)):
                diagonal_count += 1

    return diagonal_count


count_1 = 0
count_2 = 0
for i in range(len(puzzle_input)):
    for j in range(len(puzzle_input[i])):
        if is_tree(i, j):
            count_1 += scan_line(i, j)
            count_2 += scan_diagonal(i, j)

print(f"Part 1: {count_1}")
print(f"Part 2: {count_2}")
