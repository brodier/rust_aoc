use std::collections::{HashMap, HashSet};

const SET:u8 = 0;
const MUL:u8 = 1;
const DIV:u8 = 2;
const CHG:u8 = 3;
const OCT:u8 = 4;
const DEL:u8 = 5;


#[derive(Clone,Copy,Debug)]
pub struct Command(u8,u8,u8);

impl Command {
    
    fn update(&mut self, val:u8) {
        if self.0 == OCT || self.0 == DEL {
            self.0 = SET;
        }
        if self.0 == CHG {
            self.2 = val;
        } else {
            self.1 = val;
        }
    }

    fn parse(input:&str) -> Vec<Command> {
        let mut parsed_ops = Vec::new();
        let mut cur_cmd = Command(DEL,0,0);
        for &c in input.as_bytes() {
            // eprintln!("before match on {} => cur_cmd : {:?}", c, cur_cmd);
            match c {
                b']' => {
                    parsed_ops.push(cur_cmd);
                    // eprintln!("parsed command : {:?}", cur_cmd);
                    cur_cmd = Command(DEL,0,0);
                },
                b'*' => { 
                    cur_cmd.0 = MUL;
                    // eprintln!("update cur_cmd for MUL : {:?}", cur_cmd); 
                },
                b'/' => {
                    cur_cmd.0 = DIV;
                    // eprintln!("update cur_cmd for DIV : {:?}", cur_cmd); 
                },
                b'-' => {
                    cur_cmd.0 = CHG;
                    // eprintln!("update cur_cmd for CHG : {:?}", cur_cmd); 
                },
                b'o' => {
                    cur_cmd.0 = OCT;
                    // eprintln!("update cur_cmd for OCT : {:?}", cur_cmd); 
                },
                48..59 => {
                    cur_cmd.update(c-48);
                    // eprintln!("update cur_cmd for 0-9 : {:?}", cur_cmd); 
                },
                _ => {}
            }
        }
        parsed_ops
    }

    
    fn apply(&self, curr:usize) -> usize {
        match self.0 {
            SET => curr * 10 + self.1 as usize,
            MUL => curr * self.1 as usize,
            DIV => curr / self.1 as usize,
            OCT => self.oct(curr),
            DEL => curr/10,
            CHG => self.change(curr),
            _ => panic!("Unexpected value for command operation")
        }
    }

    fn change(&self, curr:usize ) -> usize {
        if curr == 0 && self.1 == 0 {
            return self.2 as usize
        }
        let mut digit_itt = 1;
        let mut result = 0;
        while curr / digit_itt > 0 {
            if (curr / digit_itt) % 10 == self.1 as usize {
                result += digit_itt * self.2 as usize;
            }  else {
                result += ((curr / digit_itt) % 10) * digit_itt
            }
            digit_itt *= 10;
        }
        result
        
    }
    
    fn oct(&self, mut curr:usize) -> usize {
        let mut result = 0;
        let mut digit_itt= 1;
        while curr > 0 {
            result += digit_itt * (curr%8);
            curr /= 8;
            digit_itt *=10;
        }
        result
    }
}

pub fn parse(input:String) -> Vec<Command> {
        Command::parse(&input)
}



pub fn part1(cmds:&Vec<Command>) -> String {
    // eprintln!("available commands : {:?}", cmds);
    let mut possible_seq:Vec<Vec<Command>> = Vec::new();
    for c1 in cmds.iter() {
        if c1.apply(0) == 0 {
            continue;
        }
        possible_seq.push(vec![*c1]);
        for c2 in cmds.iter() {
            possible_seq.push(vec![*c1,*c2]);
            for c3 in cmds.iter() {
                possible_seq.push(vec![*c1,*c2,*c3]);
            }
        }
    }
    let mut total = 0;
    let mut founds_val = HashSet::new();
    for seq in possible_seq.iter() {
        let mut result  = 0;
        for cmd in seq.iter() {
            result = cmd.apply(result);
        }
        if founds_val.insert(result) {
            // eprintln!("{}: {:?}", result, seq);
            total += result;
        } else {
            // eprintln!("seq {:?} give same result {} as another methd", seq, result);
        }
    }
    return total.to_string()
}

pub fn part2(input:&Vec<Command>) -> String {
    // for each found value test each button
    // loop starting to search from 0 value applying each button
    let mut founds_val = HashSet::new();
    let mut to_test = Vec::new();
    let mut total = 0;
    to_test.push(0);
    founds_val.insert(0);
    while let Some(val) = to_test.pop() {
        for cmd in input.iter() {
            let new_val = cmd.apply(val);
            if new_val < 10000 && founds_val.insert(new_val) {
                to_test.push(new_val);
                total += new_val;
            }
        }
    }
    total.to_string()
}
