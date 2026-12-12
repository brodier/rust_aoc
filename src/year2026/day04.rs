const COLORS:&str = "roygbv";

pub fn parse(input:String) -> String {
        input
}

fn check_candidate(bar_code:&str, inst:&[u8]) -> bool {
    let mut inst_index = 0;
    for c in bar_code.as_bytes() {
        if *c != b'?' && *c != inst[inst_index%inst.len()] {
            return false;
        }
        inst_index+=1;
    }
    return true;
}

fn fork_candidate(code_value:u8, candidates:Vec<Vec<u8>>, color_in_barcode:&Vec<u8>) -> Vec<Vec<u8>> {
    let mut new_candidates= Vec::new();
    if code_value == b'?' {
        for cand in candidates {
            for col in color_in_barcode.iter() {
                let mut new_cand = cand.clone();
                new_cand.push(col.clone());
                new_candidates.push(new_cand);
            }
        }
    } else {
        for cand in candidates {
            let mut new_cand = cand.clone();
            new_cand.push(code_value);
            new_candidates.push(new_cand);
        }
    }
    new_candidates
}

fn compute_cost(bar_code:&str) -> usize {
    if bar_code.is_empty() {
        return 0;
    }
    let mut color_in_barcode:Vec<u8> = Vec::new();
    // 1. list color used in bar_code
    // 2. buid inst from start of bar_code
    for b in COLORS.as_bytes() {
        if bar_code.as_bytes().contains(b) {
            color_in_barcode.push(*b);
        }
    }
    if color_in_barcode.is_empty() {
        return 1;
    } else if color_in_barcode.len() == 1 {
        return 1;
    }
    for len in 2..bar_code.len() {
        // 1. init candidates
        let mut candidates:Vec<Vec<u8>> = if bar_code.as_bytes()[0] == b'?' {
            color_in_barcode.iter().map(|c| vec![*c]).collect()
        } else {
            vec![vec![bar_code.as_bytes()[0]]]
        };

        for l in 1..len {
            candidates = fork_candidate(bar_code.as_bytes()[l], candidates, &color_in_barcode);
            for c in candidates.iter() {
                if check_candidate(bar_code, c) {
                    return l;
                }
            }
        }
    }
    return 0;
}

pub fn part1(input:&String) -> String {
    let mut total_cost = 0;
    for line in input.lines() {
        total_cost += compute_cost(line);
    }
    total_cost.to_string()
}

pub fn part2(_input:&String) -> String {
    "2".to_string()
}
