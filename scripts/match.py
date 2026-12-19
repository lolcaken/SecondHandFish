"""Reproducible SHF head-to-head matches, with paired colours and no adjudication.

python3 scripts/match.py ./previous ./target/release/secondhandfish --nodes 2500
Use --boards 19 25 32 19k4 25k4 32k4 for big boards and different targets.
Use --ms for a clock comparison or --log games.jsonl to archive exact histories.
Budget applies separately to each move. Only node-limited matches are deterministic.
Each pair starts after two random legal moves, within a 7×7 region near center for larger
freestyle boards. Ultimate uses the full board and follows the routing rule.
"""

import argparse
from collections import Counter
from contextlib import ExitStack, contextmanager
import hashlib
from itertools import permutations
import json
from pathlib import Path
import random
import subprocess
import time

DEFAULT_BOARDS = ["5", "7", "10", "15", "ultimate"]


def rules(board):
    if board == "ultimate":
        return board
    size, _, length = board.partition("k")
    try:
        w = int(size)
        k = int(length) if length else 4 if w <= 6 else 5
        if 4 <= w <= 32 and 3 <= k <= w:
            return f"{w} {w} {k}"
    except ValueError:
        pass
    raise argparse.ArgumentTypeError("use 4..32, optionally with a target (e.g. 19k4), or ultimate")


def board_name(text):
    rules(text)
    return text


def openings(board, seed, count):
    ultimate = board == "ultimate"
    width = 9 if ultimate else int(board.partition("k")[0])
    span = width if ultimate else min(width, 7)
    start = (width - span) // 2
    axis = range(start, start + span)
    cells = [(x, y) for x in axis for y in axis]
    pairs = [(a, b) for a, b in permutations(cells, 2)
             if not ultimate or (a[0] % 3, a[1] % 3) == (b[0] // 3, b[1] // 3)]
    if count > len(pairs):
        raise ValueError(f"{board} has at most {len(pairs)} distinct openings")
    random.Random(f"{seed}/{board}").shuffle(pairs)
    for pair in pairs[:count]:
        yield [f"{chr(65 + x)}{y + 1}" for x, y in pair]


@contextmanager
def engine(path):
    with subprocess.Popen([str(path.resolve())], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          text=True, bufsize=1) as proc:
        try:
            print("isready", file=proc.stdin)
            for line in proc.stdout:
                if line.strip() == "readyok":
                    break
            else:
                raise RuntimeError(f"{path} failed to start")
            yield proc
            print("quit", file=proc.stdin)
            proc.wait(timeout=5)
        finally:
            if proc.poll() is None:
                proc.kill()


def search(proc, board, moves, limits):
    position = f"position {rules(board)} moves {' '.join(moves)}"
    print(f"{position}\ngo threads 1 hash 1 multipv 1 depth 120 {limits}", file=proc.stdin)
    info = {}
    for line in proc.stdout:
        if line.startswith("info string error"):
            raise RuntimeError(f"{position}\n{line}")
        if line.startswith("info depth "):
            fields = line.split()
            info = dict(zip(fields[1::2], fields[2::2]))
        if line.startswith("bestmove "):
            return line.split()[1], info
    raise RuntimeError(f"Engine stopped on {position}")


def game(engines, board, opening, candidate, limits, stats):
    moves = opening.copy()
    # Engine 0 is the candidate. A terminal SHF report uses the side-to-move POV.
    while True:
        player = 0 if len(moves) % 2 == candidate else 1
        start = time.monotonic()
        move, info = search(engines[player], board, moves, limits)
        elapsed = time.monotonic() - start
        if move == "none":
            other, check = search(engines[1 - player], board, moves, "nodes 1")
            if other != "none" or check["proof"] != info["proof"] or info["proof"] not in ("draw", "loss"):
                raise RuntimeError(f"Engines disagree on terminal state {moves}")
            result = "D" if info["proof"] == "draw" else ("W" if player else "L")
            return dict(board=board, candidate="XO"[candidate], moves=moves, result=result)
        if limits.startswith("nodes") and (int(info["nodes"]) > int(limits.split()[1])
                                            or int(info["time"]) >= 60000):
            raise RuntimeError(f"Node budget exceeded or clock guard reached for {moves}")
        if move in moves:
            raise RuntimeError(f"Repeated move {move} in {moves}")
        stats[player].update(moves=1, nodes=int(info["nodes"]), depth=int(info["depth"]), seconds=elapsed)
        moves.append(move)


def report(board, outcomes, stats):
    w, d, loss = [outcomes[key] for key in "WDL"]
    score = (w + d / 2) / (w + d + loss)
    print(f"{board:>8}  {w}/{d}/{loss}  {score:.1%}", end="")
    for name, s in zip(("candidate", "previous"), stats):
        print(f"  {name} depth={s['depth']/s['moves']:.2f} nodes={s['nodes']}"
              f" wall={s['seconds']:.3f}s", end="")
    print(flush=True)


def positive(value):
    if int(value) < 1:
        raise argparse.ArgumentTypeError("must be positive")
    return int(value)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("previous", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("--boards", nargs="+", type=board_name, default=DEFAULT_BOARDS)
    parser.add_argument("--pairs", type=positive, default=8, help="opening pairs per board")
    parser.add_argument("--empty", action="store_true", help="play one pair per board from an empty grid")
    parser.add_argument("--seed", type=int, default=2026)
    parser.add_argument("--log", type=Path, help="write JSON Lines game records")
    budget = parser.add_mutually_exclusive_group()
    budget.add_argument("--nodes", type=positive)
    budget.add_argument("--ms", type=positive)
    args = parser.parse_args()
    limits = f"movetime {args.ms}" if args.ms else f"nodes {args.nodes or 2500} movetime 60000"
    meta = dict(seed=args.seed, pairs=1 if args.empty else args.pairs, boards=args.boards, limits=limits, empty=args.empty)
    for name, path in [("candidate", args.candidate), ("previous", args.previous)]:
        meta[name] = hashlib.sha256(path.read_bytes()).hexdigest()
    print(json.dumps(meta), flush=True)
    total = Counter()
    aggregate = [Counter(), Counter()]
    with ExitStack() as stack:
        engines = [stack.enter_context(engine(path)) for path in (args.candidate, args.previous)]
        log = stack.enter_context(args.log.open("x")) if args.log else None
        if log:
            print(json.dumps(meta), file=log)
        for board in args.boards:
            outcomes = Counter()
            stats = [Counter(), Counter()]
            for opening in ([[]] if args.empty else openings(board, args.seed, args.pairs)):
                for candidate in (0, 1):
                    record = game(engines, board, opening, candidate, limits, stats)
                    outcomes[record["result"]] += 1
                    if log:
                        print(json.dumps(record), file=log, flush=True)
            report(board, outcomes, stats)
            total.update(outcomes)
            for counters, data in zip(aggregate, stats):
                counters.update(data)
    report("overall", total, aggregate)


if __name__ == "__main__":
    main()
