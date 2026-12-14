use std::io;
use std::collections::HashMap;

fn main()
{
    let mut map //: HashMap<u32, u32> 
    	= HashMap::new();
    let how_many = 3;

	loop {
		let mut input = String::new();
	    io::stdin()
	        .read_line(&mut input)
	        .expect("Failed to read line");

        if input.len() < 1 { break; }

        let val: u32 = match input.trim().parse() {
            Ok(_v) => _v,
            Err(_) => break
        };

        map.entry(val).and_modify(|counter| *counter += 1).or_insert(1);
    };

    let (a1, a2) = {
        let mut product = 1;
        let mut lp = 1;
        for _i in 0..how_many {
        	let (mut best, mut max) = (0, 0);
    		for (_key, _val) in map.iter() {
    			if max < *_val { (best, max) = (*_key, *_val); }
    		}
    		product *= best;

        	let (mut lbest, mut min) = (0, 0x7FFFFFFF);
    		for (_key, _val) in map.iter() {
    			if min > *_val { (lbest, min) = (*_key, *_val); }
    		}
    		lp *= lbest;

    		map.remove(&best);
    		map.remove(&lbest);
        }
        (product, lp)
    };

    println!("{a1}\n{a2}");
}