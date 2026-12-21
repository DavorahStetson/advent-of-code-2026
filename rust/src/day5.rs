use std::io;

// this is like a C typedef.
type CountType = u32;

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
// So, let's lump those polymorphically according to a button's ability to be Push()'d.
trait Button {
	fn Push(&self, value : CountType) -> CountType;
}

struct Appender {
	x : CountType
}
impl Button for Appender { // syntax x
	fn Push(&self, value : CountType) -> CountType {
		value * 10 + self.x // right append
	}
}
struct Multiplier {
	x : CountType
}
impl Button for Multiplier { // syntax *x
	fn Push(&self, value : CountType) -> CountType {
		value * self.x
	}
}
struct Divider { // syntax /x
	x : CountType
}
impl Button for Divider {
	fn Push(&self, value : CountType) -> CountType {
		value / self.x
	}
}
struct Replacer { // replace x with y, syntax x->y
	x : CountType,
	y : CountType
}
impl Button for Replacer {
	fn Push(&self, value : CountType) -> CountType {
		let mut mag :CountType = 1; // powers of 10
		let mut value = value;
		let mut out = value;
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
	fn Push(&self, value : CountType) -> CountType {
		let mut mag :CountType = 1; // powers of 10
		let mut value = value; // decompose
		let mut out :CountType = 0;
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
	fn Push(&self, value : CountType) -> CountType {
		value / 10
	}
}

fn main() {

	let mut buttons :Vec<Box<dyn Button>> = Vec::new();
    let line = { // make immutable
	    let mut line = String::new();
	    io::stdin().read_line(&mut line).expect("Could not read line!");
	    // line = *line.trim();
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
    		if let (Ok(x), Ok(y)) = (x.parse::<u32>(), y.parse::<u32>()) {
    			buttons.push(Box::new(Replacer { x: x, y: y }));
    		}
    	}
    	else if let Ok(x) = matl.parse() {
			buttons.push(Box::new(Appender { x: x }));
    	}
    	else { 
    		panic!("Could not parse button input: {matl}"); 
    	}
    }

    // TODO: parse them (match pattern?) 
    // probably try this, try this, try this in descending specificity like
    // bksp, oct, -> replacer, multiplier, divider, else appender.

    // TODO: part 1 solution
    // let num_buttons = buttons.len();
    // let mut num_poss = 1;
    // let mut presses = [0; MAX_PRESSES]; // the script for button presses
    // for num in 1..=MAX_PRESSES { // script lengths
    // 	num_poss *= num_buttons; // given this many presses, there's that many button press combos
    // 	let mut edit = num - 1; // index into the script next to increment
    // 	for i in 1..num_poss {
    // 		// TODO: follow the script and obtain value
    		
    // 		// TODO: use a HashSet from std::collections to collect unique values
    // 		// I wonder if it's faster to insert them here then iterate later to sum
    // 		// or check if !set.contains(val) { set.insert(val); cnt += val; }
    // 		// it's probly the same lookup so I guess the savings is just the iterator, tiny in comparison.

    // 		// increment the plan
    // 		while presses[edit] >= num_buttons {
    // 			presses[edit] = 0; // overflow
    // 		}
    // 		presses[edit] += 1;
    // 		edit = num_buttons;
    // 	}
    // }
}
