use std::io;

const ILLEGIBLE :char = '?';
const MAX_BARCODE :usize = 8; // just for part 1. It doesn't matter much, bigger hurts nothing.

// fn min(left :usize, right :usize) -> usize {
//     return if left < right { left } else { right }
// }

fn main()
{
    let mut total = 0;
    let mut all = String::new(); // all text
    loop {
        let line = { // make immutable
            let mut line = String::new();
            io::stdin().read_line(&mut line).expect("Could not read line!");
            // line = *line.trim();
            line
        };
        let barcode = line.trim();
        all.push_str(&barcode);

        if barcode.len() < 1 { break; }


        let extent = barcode.len();
        let mut best = extent; // worst case
        'width: for wid in 1..extent { // instruction width, yes, it goes up to extent-1.
            // the sliding-window of constraints - becoming the printer instruction seq
            let mut wnd = [ILLEGIBLE; MAX_BARCODE];
            let mut i = 0; // window index for comparison - valid 0..wid

            for ch in barcode.chars() {
                if ch == ILLEGIBLE { } // no constraint. do nothing
                else if wnd[i] == ILLEGIBLE { wnd[i] = ch; } // constraint tightened
                else if wnd[i] != ch { continue 'width; } // violate constraints, this size won't work.
                i += 1;
                i %= wid;
            }
            // made it this far: this one will work.
            // let window :String = wnd.iter().collect();
            // println!("Instruction: {window}"); 
            best = wid;
            break;
        }
        total += best;
    }
    println!("Part 1: {total}");

    let mut wnd : Vec<char> = Vec::new(); // Part 2 solution instruction
    // the sequence is now of any length you can imagine. Typical input is 20k chars
    // at O(x2) that's manageable, < 400e6 basic checks = ezpz

    let extent = all.len();
    let mut best = extent;
    'width: for wid in 1..extent { // instruction width
        // the sliding-window of constraints - becoming the printer instruction seq
        wnd.clear();
        while wnd.len() < wid { wnd.push(ILLEGIBLE); }
        let mut i = 0; // window index for comparison - valid 0..wid

        for ch in all.chars() {
            if ch == ILLEGIBLE { } // no constraint. do nothing
            else if wnd[i] == ILLEGIBLE { wnd[i] = ch; } // constraint tightened
            else if wnd[i] != ch { continue 'width; } // violate constraints, this size won't work.
            i += 1;
            i %= wid;
        }
        // made it this far: this one will work.
        best = wid;
        break;
    }
    println!("Part 2: {best}");
}