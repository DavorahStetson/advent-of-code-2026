use std::io;

fn coord(c:char) -> i32 {
    return match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => -1
    };
}

// I've gotten this wrong twice so fn it
fn distance(from:u32, to:u32) -> u32 {
    return if from == to { COUNT } else { (to + COUNT - from) % COUNT };
}

const COUNT:u32 = 6; // yeehaw hardcode

fn main()
{
    let mut pos :u32 = 0;
    let mut cnt :u32 = 0;
    let mut counts = [0; COUNT as usize]; // array of zeros COUNT long, for count of each cmd

    let line = { // make immutable
        let mut line = String::new();
        io::stdin().read_line(&mut line).expect("Could not read line!");
        line
    };

	for ch in line.chars() {
        let next = match coord(ch) {
            _c if _c < 0 => break,
            _c => _c as u32
        };
        counts[next as usize] += 1; // collect counts for part2

        let mv :u32 = distance(pos, next);
        cnt += mv;
        pos = next;
    };

    let mut moves = 0;
    let mut next = 0; // next target position, start at 0 so next = 0
    let mut pos = 0; // start at red, again.
    for _i in 0..COUNT { // again just a count - next move is separate topic
        if counts[next as usize] > 0 {
            moves += (counts[next as usize] - 1) * COUNT  // repeated max hops
                + distance(pos, next); // the actual move
            pos = next; // actually make the move.
        } // else don't add & don't move, but always look for next move.

        // the best move is the furthest right.
        // On a functionally-circular coordinate system, that's one to the left.
        next = (next + COUNT - 1) % COUNT;
    }

    println!("{cnt}\n{moves}");
}
