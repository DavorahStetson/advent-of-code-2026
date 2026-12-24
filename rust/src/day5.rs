use std::io;
use std::collections::HashSet;

// this is like a C typedef.
type CountType = u32;
const MAX_PRESSES :usize = 3;

// for this problem, I have to learn object-oriented concepts in rust.
// Or that is the best way.
// Basically, I have to define a set of different operators that work on the current number.
// They work different ways and are not simple unary ops e.g. make negative, double it, etc.
// but require some info specified by the problem input i.e. replace 1 -> 2 or append 9.
// the operators are all naturally binary, operating on the current total
// and info contained in self (by borrowed reference, &self), and of course the total,
// which is passed in and kept by the main loop.
// The &self-contained data is why I can't just define a function / lambda for the buttons array.
// Sure, the main loop could keep the button data to parse apart to understand how to call those,
// but that is major code smell. 
// So, let's lump those polymorphically according to a button's ability to be press()'d.
trait Button {
	fn press(&self, value : CountType) -> CountType;
}

struct Appender {
	x : CountType
}
impl Button for Appender { // syntax x
	fn press(&self, value : CountType) -> CountType {
		value * 10 + self.x // right append
	}
}
struct Multiplier {
	x : CountType
}
impl Button for Multiplier { // syntax *x
	fn press(&self, value : CountType) -> CountType {
		value * self.x
	}
}
struct Divider {
	x : CountType
}
impl Button for Divider { // syntax /x
	fn press(&self, value : CountType) -> CountType {
		value / self.x
	}
}
struct Replacer { // replace x with y, syntax x->y
	x : CountType,
	y : CountType
}
impl Button for Replacer {
	fn press(&self, value : CountType) -> CountType {
		let mut mag :CountType = 1; // powers of 10
		let mut out :CountType = 0; // return value
		let mut value = value;
		if value == 0 && self.x == 0 {
			return self.y;
		}
		while value > 0 {
			let mut digit = value % 10;
			if digit == self.x { // replace
				digit = self.y;
			}
			out += digit * mag; // put that digit in its place
			value /= 10;
			mag *= 10;
		}
		out
	}
}
struct Octalizer { // transform to octal representation - syntax oct
}
impl Button for Octalizer {
	fn press(&self, value : CountType) -> CountType {
		let mut mag :CountType = 1; // powers of 10
		let mut out :CountType = 0; // return value
		let mut value = value; // decompose
		while value > 0 {
			out += (value % 8) * mag;
			value /= 8;
			mag *= 10;
		}
		out
	}
}
struct Backspacer { // syntax bksp
}
impl Button for Backspacer {
	fn press(&self, value : CountType) -> CountType {
		value / 10
	}
}

fn main() {

	let mut buttons :Vec<Box<dyn Button>> = Vec::new();
    let line = { // make immutable
	    let mut line = String::new();
	    io::stdin().read_line(&mut line).expect("Could not read line!");
	    line
    };

    // don't know why, but if I don't trim() the line,
    // last input still has the ] right bracket still on and it panics.
    for btn in line.trim().split(' ') {

    	// println!("Parsing: {btn}");
    	let matl = btn.trim_matches(&['[',']']); // de-bracketize
    	// println!("Parsing: {matl}");

    	if "bksp" == matl {
			buttons.push(Box::new(Backspacer { }));
    	}
    	else if "oct" == matl {
			buttons.push(Box::new(Octalizer { }));
    	}
    	else if matl.starts_with('*') {
    		if let Ok(x) = matl[1..].parse() {
    			buttons.push(Box::new(Multiplier { x: x }));
    		}
    	}
    	else if matl.starts_with('/') {
    		if let Ok(x) = matl[1..].parse() {
    			buttons.push(Box::new(Divider { x: x }));
    		}
    	}
    	else if let Some((x, y)) = matl.split_once("->") {
    		if let (Ok(x), Ok(y)) = (x.parse::<CountType>(), y.parse::<CountType>()) {
    			buttons.push(Box::new(Replacer { x: x, y: y }));
    		}
    	}
    	else if let Ok(x) = matl.parse() {
			buttons.push(Box::new(Appender { x: x }));
    	}
    	else { 
    		panic!("Could not parse button input: {}", matl); 
    	}
    }

    // part 1 solution
    let num_buttons = buttons.len();
    // let mut num_poss = 1;
    let mut set :HashSet<CountType> = HashSet::new();
    for num in 1..=MAX_PRESSES { // script lengths

    	// num_poss *= num_buttons; // given this many presses, there's that many button press combos
    	let mut edit = num - 1; // index into the script next to increment
    	let mut presses = [0; MAX_PRESSES]; // the script for button presses

    	'this_script_len: loop {
			let mut val :CountType = 0;
    		for mv in 0..num { // which move in the script
    			let ix = presses[mv]; // index of the button we'll press
    			let btn = &buttons[ix];
    			val = btn.press(val); // do it to it
    		}

    		// use a HashSet from std::collections to collect unique values
    		// I wonder if it's faster to insert them here then iterate later to sum
    		// or check if !set.contains(val) { set.insert(val); cnt += val; }
    		// it's probly the same lookup so I guess the savings is just the iterator, tiny in comparison.
    		set.insert(val);

    		// increment the plan
    		loop {
    			presses[edit] += 1;
    			if presses[edit] < num_buttons { 
    				break; 
    			}

    			// otherwise: 
    			presses[edit] = 0; // overflow
    			if edit < 1 { break 'this_script_len; } // that's all folks
    			edit -= 1;
    		}
    		edit = num - 1;
    	}
    }

    let mut sum :CountType = 0;
    for num in set.iter() {
    	sum += num;
    }
    println!("Part 1: {sum}");


    // I don't feel like replacing the part 1 solution with the part 2 solution
    fn part2(value :CountType, set :&mut HashSet<CountType>, buttons :&Vec<Box<dyn Button>>) {
    	for btn in buttons {
    		let val = btn.press(value);
    		if val > 9999 { continue; } // only 4 digits
    		if !set.contains(&val) {
    			set.insert(val);
    			part2(val, set, buttons);
    		}
    	}
    }

    // annnnnnnd........ NOW!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!
    // IIIiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiit's TIIIIIIIIIIIIIIIIIIIIIIIIIIIIIIME!!!!!!!!!!!!!!!!!!!
    let mut set2 :HashSet<CountType> = HashSet::new();
    part2(0, &mut set2, &buttons);

    let mut total2 :CountType = 0;
    for val in set2 {
    	total2 += val;
    }
    println!("Part 2: {total2}");
}
