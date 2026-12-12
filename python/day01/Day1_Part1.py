"""
Advent of Code 2026 - Day 1, Part 1: Dusty Shed

Goal: find the three IDs that appear most often in the list,
then multiply those three IDs together.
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
# STEP 3: Pick the top three and multiply them
# ---------------------------------------------------------------
def solve(ids):
    counts = count_ids(ids)

    # most_common(3) gives the 3 biggest tallies as (ID, count) pairs,
    # sorted from most common to least common.
    top_three = counts.most_common(3)

    # Multiply just the IDs (not the counts) together.
    product = 1                               # start at 1 because 1 * x = x
    for the_id, how_many in top_three:
        product *= the_id

    return top_three, product, counts


# ---------------------------------------------------------------
# STEP 4: Run it and show the answer
# ---------------------------------------------------------------
if __name__ == "__main__":
    filename = sys.argv[1] if len(sys.argv) > 1 else "Day_1_Input.txt"
    ids = read_ids(filename)
    top_three, product, counts = solve(ids)

    print("Total IDs read:", len(ids))
    print("Top three (ID, times seen):", top_three)

    # Safety check: is there a tie for third place? If the 4th ID has the
    # same count as the 3rd, the puzzle's "top three" would be unclear.
    ranked = counts.most_common(4)
    if len(ranked) == 4 and ranked[3][1] == ranked[2][1]:
        print("WARNING: tie for third place:", ranked[2:])

    print("Answer (the three IDs multiplied):", product)
