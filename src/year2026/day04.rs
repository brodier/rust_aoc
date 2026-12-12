pub fn parse(input:String) -> String {
        input
}

fn compute_cost(bar_code:&str) -> usize {
    let bar_code = bar_code.as_bytes();
    let mut min_len = 1;
    loop {
        let mut start_pos = 0;
        while start_pos < min_len {
            let mut current_color = b'?';
            let mut pos = start_pos;
            while pos < bar_code.len() {
                if bar_code[pos] !=  current_color {
                    if bar_code[pos] != b'?' && current_color != b'?' {
                        min_len += 1;
                        start_pos = min_len;
                        break;
                    } 
                    if current_color == b'?' {
                        current_color = bar_code[pos];
                    }
                }
                pos+=min_len;
            }
            start_pos += 1;
            if start_pos == min_len {
                return min_len;
            }
        }

    }
}

pub fn part1(input:&String) -> String {
    let mut total_cost = 0;
    for line in input.lines() {
        let cost = compute_cost(line); 
        // eprintln!("bar code: <{}> is evaluate to: {}", line, cost);
        total_cost += cost;
    }
    total_cost.to_string()
}

pub fn part2(input:&String) -> String {
    let new_input:String = input.split_whitespace()
        .map(|w| String::from_utf8(w.into()).unwrap())
        .collect();
    compute_cost(&new_input).to_string()
}
