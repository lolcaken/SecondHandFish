"""Verify the selfplay CSV using only Python's standard library."""
import collections
import csv
import json
import re
import sys


def verify(row):
    n, k, op = (int(row[key]) for key in ("size", "k", "opening"))
    moves = row["moves"].split()
    if not (2 <= k <= n <= 32 and len(moves) == int(row["plies"])):
        raise ValueError("Bad game parameters")
    grid = {}
    winner = None
    for ply, text in enumerate(moves):
        if winner:
            raise ValueError("Move after win")
        m = re.fullmatch(r"([A-Z]+)([1-9]\d*)", text)
        if not m:
            raise ValueError(text)
        x = 0
        for char in m[1]:
            x = 26 * x + ord(char) - 64
        x -= 1
        y = int(m[2]) - 1
        if not (0 <= x < n and 0 <= y < n) or (x, y) in grid:
            raise ValueError(f"Illegal square {text}")
        if op and ply < 2:
            offset = [(0, 0), (1, 0), (1, 1), (-2, 0), (1, -2), (-2, -2),
                      (-3, 0), (3, 1), (-2, 3), (4, 4)][op if ply else 0]
            if (x - n // 2, y - n // 2) != offset:
                raise ValueError("Wrong start")
        mark = grid[x, y] = "XO"[ply % 2]
        for dx, dy in [(1, 0), (0, 1), (1, 1), (1, -1)]:
            length = 1
            for sign in [-1, 1]:
                a, b = x + sign * dx, y + sign * dy
                while grid.get((a, b)) == mark:
                    length += 1
                    a, b = a + sign * dx, b + sign * dy
            if length >= k:
                winner = mark
    if not winner and len(grid) == n * n:
        winner = "Draw"
    if winner != row["winner"]:
        raise ValueError(f"Unexpected outcome {winner}")
    return n, k, op


def check_match(path):
    """Read the paired SHF match format for square K-in-a-row games."""
    with open(path, encoding="utf-8") as f:
        meta = json.loads(next(f))
        rows = [json.loads(line) for line in f]
    if len(rows) != 2 * meta["pairs"] * len(meta["boards"]):
        raise ValueError("Incomplete match")
    outcomes = collections.Counter()
    for i, row in enumerate(rows):
        board = row["board"]
        if board != meta["boards"][i // (2 * meta["pairs"])] or row["candidate"] != "XO"[i % 2]:
            raise ValueError("Bad pairing")
        n, _, k = board.partition("k")
        opening = 0 if meta["empty"] else 2
        if i % 2 and row["moves"][:opening] != rows[i - 1]["moves"][:opening]:
            raise ValueError("Mismatched start")
        other = "O" if row["candidate"] == "X" else "X"
        winner = {"W": row["candidate"], "L": other, "D": "Draw"}[row["result"]]
        verify(dict(size=n, k=k or (4 if int(n) <= 6 else 5), opening=0, winner=winner,
                    moves=" ".join(row["moves"]), plies=len(row["moves"])))
        outcomes[row["result"]] += 1
    print(path, len(rows), "games verified", dict(outcomes))


def check(path):
    with open(path, newline="", encoding="utf-8") as f:
        rows = list(csv.DictReader(f))
    if not rows:
        raise ValueError("No games")
    games = set()
    counts = collections.defaultdict(collections.Counter)
    for row in rows:
        game = verify(row)
        if game in games:
            raise ValueError(f"Repeated opening {game}")
        games.add(game)
        counts[game[1]][row["winner"]] += 1
    sizes = {n for n, _, _ in games}
    starts = {op for _, _, op in games}
    expected = {(n, k, op) for n in sizes for k in range(2, min(n, 10) + 1)
                for op in starts}
    if games != expected:
        raise ValueError(f"Missing games {sorted(expected - games)}")
    print(path, len(games), "games verified,", sum(int(r["plies"]) for r in rows), "plies")
    print(" K    X    O  Draw")
    for k, count in sorted(counts.items()):
        print(f"{k:2} {count['X']:4} {count['O']:4} {count['Draw']:5}")


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit("Usage: python3 scripts/verify_rows.py SELFPLAY.csv [MATCH.jsonl ...]")
    for filename in sys.argv[1:]:
        if filename.endswith(".jsonl"):
            check_match(filename)
        else:
            check(filename)
