"""
Advent of Code 2026 - Day 1 Update - Part 2 added: Dusty Shed

Part 1: multiply the three MOST common IDs together.
Part 2: multiply the three LEAST common IDs together.
"""

import sys
from collections import Counter


# ---------------------------------------------------------------
# STEP 1: Read the puzzle input
# ---------------------------------------------------------------
def read_ids(filename):
    """Open the file and turn every line into a whole number."""
    ids = []                                  # an empty list to collect IDs
    with open(filename) as f:                 # open the file (closes itself later)
        for line in f:                        # go through the file one line at a time
            line = line.strip()               # remove stray spaces and the newline
            if line:                          # skip any blank lines
                ids.append(int(line))         # turn the text "57" into the number 57
    return ids


# ---------------------------------------------------------------
# STEP 2: Count how many times each ID appears
# ---------------------------------------------------------------
def count_ids(ids):
    """Return a Counter, which works like a tally chart: {ID: how_many_times}."""
    return Counter(ids)


# ---------------------------------------------------------------
# STEP 3: Multiply a group of (ID, count) pairs together
# ---------------------------------------------------------------
def multiply_ids(pairs):
    """Multiply just the IDs (not the counts) from a list of (ID, count) pairs."""
    product = 1                               # start at 1 because 1 * x = x
    for the_id, how_many in pairs:
        product *= the_id
    return product


# ---------------------------------------------------------------
# PART 1: three most common IDs
# ---------------------------------------------------------------
def solve_part1(counts):
    # most_common(3) gives the 3 biggest tallies as (ID, count) pairs,
    # sorted from most common to least common.
    top_three = counts.most_common(3)
    return top_three, multiply_ids(top_three)


# ---------------------------------------------------------------
# PART 2: three least common IDs
# ---------------------------------------------------------------
def solve_part2(counts):
    # Sort every (ID, count) pair by its count, smallest count first.
    # key=lambda pair: pair[1] means "look at the count (second item) to decide order".
    ranked = sorted(counts.items(), key=lambda pair: pair[1])

    # The first three pairs are the three rarest IDs.
    bottom_three = ranked[:3]
    return bottom_three, multiply_ids(bottom_three), ranked


# ---------------------------------------------------------------
# STEP 4: Run it and show the answers
# ---------------------------------------------------------------
if __name__ == "__main__":
    filename = sys.argv[1] if len(sys.argv) > 1 else "Day_1_Input.txt"
    ids = read_ids(filename)
    counts = count_ids(ids)                   # count once, use for both parts

    print("Total IDs read:", len(ids))
   
    # ----- Part 1 -----
    top_three, answer1 = solve_part1(counts)
    print("\n--- Part 1 ---")
    print("Top three (ID, times seen):", top_three)

    # Safety check: a tie for third place would make "top three" unclear.
    top_four = counts.most_common(4)
    if len(top_four) == 4 and top_four[3][1] == top_four[2][1]:
        print("WARNING: tie for third place:", top_four[2:])
    print("Part 1 answer:", answer1)

    # ----- Part 2 -----
    bottom_three, answer2, ranked = solve_part2(counts)
    print("\n--- Part 2 ---")
    print("Bottom three (ID, times seen):", bottom_three)

    # Safety check: a tie for third-rarest would make "three leaset common" unclear.
    if len(ranked) >= 4 and ranked[3][1] == ranked[2][1]:
       print("WARNING: tie for third-rarest:", ranked[2:4])
    print("Part 2 answer:", answer2)
