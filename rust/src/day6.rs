use std::io;
use std::collections::HashMap;
use std::collections::HashSet;

type ID = usize;
const NONE : ID = 0;

struct Node {
	id : ID,
	pub depth :usize, // for algo.
	cx : [ID; 4] 	// connections
}
impl Node {
	fn new(_id :ID) -> Node {
		Node { id: _id, cx: [NONE; 4], depth: 0 }
	}
	fn count(&self) -> usize { // returns number of connections
		let mut i = 0;
		while i < 4 && self.cx[i] != NONE { i += 1 }
		i
	}
	fn connect(&mut self, _id :ID) -> usize { // returns number of connections
		// if self.id == _id { return self.count(); } // really tho?
		for i in 0..4 {
			if self.cx[i] == NONE || self.cx[i] == _id {
				self.cx[i] = _id;
				return i + 1;
			}
		}
		println!("Trying to insert ID: {}, cxns: {:?}", _id, self.cx);
		panic!("Node already full!");
	}
}
// impl Clone for Node {
// 	fn clone(&self) -> Node {
// 		Node { id: self.id, cx: self.cx.clone(), depth: self.depth }
// 	}
// }

fn main() {
	let mut lights :Vec<Node> = Vec::new();
	let mut idmap :HashMap<ID, usize> = HashMap::new();
	let mut num_cxns :usize = 0;

	loop {
	    let line = { // make immutable
		    let mut line = String::new();
		    io::stdin().read_line(&mut line).expect("Could not read line!");
		    line
	    };

	    // parse IDs
	    let mut ix = 0;
		let mut ids = [NONE; 5]; // IDs on this line. One is "first" then up to 4 connections.
    	for item in line.trim().split(&['-', ',']) {
    		if let Ok(id) = item.parse() {
    			ids[ix] = id;
    			ix += 1;
    		}
    		else { break; }
    		if ix >= 5 { break; }
    	}
    	if ix < 1 { break; } // done parsing.

    	// make connected Nodes from the IDs
    	let mut first = Node::new(ids[0]);
    	for i in 1..5 {
    		let id = ids[i];
    		if id == NONE { break; }

			// connect the node & the first node together.
			first.connect(id);
			num_cxns += 1; // that is ONE connection.

			// only add the node to the vector if it doesn't exist yet.
			// either way link that one to this first also.
			if let Some(other) = idmap.get(&id) {
				lights[*other].connect(first.id);
			}
			else {
				idmap.insert(id, lights.len());
				let mut node = Node::new(id);
				node.connect(first.id);
				lights.push(node);
			}
    	}

		// it may be that the first in this line already exists in the vector, if so find it.
		if let Some(ix) = idmap.get(&first.id) {
			let actual = &mut lights[*ix];
			for id in first.cx { // merge in new connections declared here.
				if id == NONE { break; }
				actual.connect(id);
			}
		}
		else { // insert new
			idmap.insert(first.id, lights.len());
			lights.push(first);
		}
	}

	let num_cxns = num_cxns; // move: now immutable
	let idmap = idmap; // move: now immutable

	let num_nodes = lights.len();
	if num_nodes == 1 {
		for node in &lights {
			let id = node.id;
			println!("{id}");
			return;
		}
	}
	else { // diagnostic: Should be square map with odd-sized width
		// for a square map num_nodes wide, with every node maximally connected, 
		// the number of horizontal connections is (num_nodes-1) * num_nodes.
		// Add vertical, you have 2*num_nodes*(num_nodes-1).
		// with that equal to some count C, num_nodes^2 - num_nodes - C/2 = 0
		// so the quadratic formula gives us solution (1 +/- sqrt(1 + 2C)) / 2.
		// only certain numbers make that integral.
		// easier way to verify, try a bunch of widths and one should be EQUAL to the count.
		// but exceed it, and bad.
		// that's just for number of connections, even simpler to check node count.
		for i in 0..100 {
			let wid = 3 + 2*i; // keep em odd
			let wid2 = wid*wid;
			if wid2 > num_nodes { panic!("Map is invalid - number of nodes {}", num_nodes); }
			if wid2 == num_nodes { break; } // no problem

			let cxn_cnt = 2 * wid * (wid-1);
			if cxn_cnt > num_cxns { panic!("Map is invalid - number of connections {}", num_cxns); }
			if cxn_cnt == num_cxns { break; } // no problem
		}
	}

	// TODO: consider merely removing from idmap - no longer accessible.
	let mut past :HashSet<ID> = HashSet::with_capacity(num_nodes);

	// find corners: count() == 2.
	let mut found = 0;
	for node in &lights {
		if node.count() == 2 {
			found += 1;
			if found > 4 { panic!("More than 4 corners found!"); }
			past.insert(node.id);
		}
	}
	if found < 4 { panic!("Less than 4 corners found!"); }

	let mut current :HashSet<ID> = HashSet::with_capacity(num_nodes);
	for node in &lights { // find outer shell: count() == 3
		if node.count() == 3 {
			current.insert(node.id);
			past.insert(node.id);
		}
	}

	// ok, now step inside. 
	let (mut highest_depth, mut center_id) = (0, NONE);
	while current.len() > 0 { // foreach depth
		let mut next :HashSet<ID> = HashSet::with_capacity(num_nodes); // TODO: swizzle between two -> current & next are just borrows
		for id in current {
			let (depth, cxns) = { // extract needed data: fixes the ownership hassle.
				let node = &lights[idmap[&id]]; // borrow immutable reference
				(node.depth, node.cx)			// get the data.
			};
			// let node = lights[idmap[&id]].clone(); // less efficient

			for id in cxns {
				if id == NONE { break; }
				if past.contains(&id) { continue; } // don't touch that.

				// great, this is one level down. Collect its ID for the next outer loop.
				next.insert(id);
				let other = &mut lights[idmap[&id]];
				other.depth = depth + 1;
				past.insert(id);

				// could this be the one?
				if highest_depth < other.depth {
					(highest_depth, center_id) = (other.depth, id);
				}
			}
		}
		current = next;
	}
	println!("The center node is {center_id} at depth {highest_depth}.");
}