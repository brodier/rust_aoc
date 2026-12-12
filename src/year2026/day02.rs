const COLORS:&str = "roygbv";
const SORT_COLORS:&str = "rvbgyo";

pub fn parse(input:String) -> String {
        input
}

fn convert_as_idx(color:&u8) -> usize {
    for (idx, c)  in COLORS.bytes().enumerate() {
        if &c==color {
            return idx;
        }        
    }
    panic!("Unknown color");
}

fn convert_for_sort_as_idx(color:&u8) -> usize {
    for (idx, c)  in SORT_COLORS.bytes().enumerate() {
        if &c==color {
            return idx;
        }        
    }
    panic!("Unknown color");
}



pub fn part1(input:&String) -> String {
    let mut dist = 0;
    let mut cur_pos = 0;
    for c in input.as_bytes() {
        let next_idx = convert_as_idx(c);
        dist += if next_idx > cur_pos { next_idx - cur_pos } else { 6 + next_idx - cur_pos};
        cur_pos = next_idx;
    }
    dist.to_string()
}

pub fn part2(input:&String) -> String {
    let mut sorted_program = Vec::new();
    for color in input.bytes() {
        sorted_program.push(color);
    }
    sorted_program.sort_by(|a,b| convert_for_sort_as_idx(a).cmp(&convert_for_sort_as_idx(b)));
    let result = String::from_utf8(sorted_program).unwrap();
    // eprintln!("sorted_program : {}", result);
    part1(&result)
}
