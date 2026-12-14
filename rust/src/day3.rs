use std::io;
use std::cmp::min;

fn main() {
	let mut map :Vec<Vec<char>> = Vec::new();

	loop {
	    let line = { // make immutable
	        let mut line = String::new();
	        match io::stdin().read_line(&mut line) {
	        	Ok(result) => result,
	        	Err(_) => break
	        };
	        line
	    };
        if line.trim().len() < 1 { break; }

	    map.push(line.chars().collect()); // vec of chars for random access
	}

	let (xmax, ymax) = (map[0].len(), map.len());

	let mut cnt = 0;
	for x in 0..xmax-1 {
		for y in 0..ymax-1 {
			if map[y][x] != '#' { continue } // OnlyTrees
			// let mut promising = true;
			'looksquare: for xs in 1..min(xmax-x,ymax-y) { // xsize
				let ys = xs; // TODO: what if part 2 asks for a rectangle not a square? loop on this.
				// if !promising { continue; }

				for mv in 0..1<<2 { // binary
					let (xo, yo) = ( // x- & y-other
							if 0 != mv&1 { x + xs } else {x},
							if 0 != mv&2 { y + ys } else {y},
						);
					if map[yo][xo] != '#' { // better be a tree!
						continue 'looksquare;
					}
				}
				// made it? You're a wizard, harry
				cnt += 1;
			}
		}
	}
	println!("{cnt}");
}