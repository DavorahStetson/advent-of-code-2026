use std::io;

const ILLEGIBLE :char = '?';
const MAX_BARCODE :usize = 8;

// fn min(left :usize, right :usize) -> usize {
//     return if left < right { left } else { right }
// }

fn main()
{
    let mut total = 0;
    loop {
        let line = { // make immutable
            let mut line = String::new();
            io::stdin().read_line(&mut line).expect("Could not read line!");
            // line = *line.trim();
            line
        };
        let barcode = line.trim();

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
    println!("{total}");
}