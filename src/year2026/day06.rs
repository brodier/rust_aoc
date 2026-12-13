use std::{collections::HashMap, unreachable};


pub struct Connectom (HashMap<usize, [usize;4]>);

impl Connectom {
    fn new() -> Connectom {
        Connectom(HashMap::new())
    }

    fn set(&mut self, a:usize,b:usize) {
        if ! self.0.contains_key(&a) {
            self.0.insert(a, [0,0,0,0]);
        }
        let mut itt = 0;
        while self.0[&a][itt] > 0 {
            itt+=1;
        }
        self.0.get_mut(&a).unwrap()[itt] = b;
    }

    fn nb_links(&self, id:usize) -> usize {
        let elem = self.0[&id];
        let mut itt = 0;
        while itt < 4 && elem[itt] > 0 {
            itt += 1;
        }
        itt
    }

    fn link(&mut self, a:usize, b:usize) {
        self.set(a,b);
        self.set(b,a);
    }

    fn is_corner(links:&[usize;4]) -> bool {
        links[2] == 0 && links[3] == 0 
    }

    fn find_corner(&self) -> usize {
        for (&id,links) in self.0.iter() {
            if Self::is_corner(links) {
                return id;
            }
        }
        unreachable!("Should never pass here");
    }

    fn find_next_border(&self, from:usize, to:usize) -> Option<usize> {
        let next_elem = self.0[&to];
        if next_elem[2] == 0 {
            return None;
        }
        for i in 0..3 {
            if next_elem[i] == from {
                continue;
            }
            if self.0[&next_elem[i]][3] > 0 {
                continue;
            }
            return Some(next_elem[i]);
        }
        unreachable!("Should never pass here");
    }

    fn get_border_middle(&self, corner_id:usize, border_id:usize) -> (usize,usize,usize) {
        let mut cursor_id = border_id;
        let mut from = corner_id;
        let mut length_counter = 2;
        while let Some(next_node) = self.find_next_border(from, cursor_id) {
            from = cursor_id;
            cursor_id = next_node;
            length_counter += 1;
        }
        eprintln!("border length = {}", length_counter);
        // go back
        let mut from_cursor_a = cursor_id;
        let mut cursor_a = from;
        let mut from_cursor_b = corner_id;
        let mut cursor_b= border_id;
        while cursor_a != cursor_b {
            let next_cursor_a = self.find_next_border(from_cursor_a, cursor_a).unwrap();
            from_cursor_a = cursor_a;
            cursor_a = next_cursor_a;
            let next_cursor_b = self.find_next_border(from_cursor_b, cursor_b).unwrap();
            from_cursor_b = cursor_b;
            cursor_b = next_cursor_b;
        }
        return (from_cursor_b, cursor_a, from_cursor_a);
    }

    fn go_through_center(&self, previous:usize, current:(usize,usize,usize)) -> (usize,usize,usize) {
        eprintln!("go_through_center {},{:?}", previous, current);
        let from_link = self.0[&current.1];
        let mut link0 = 0;
        let mut link1 = 0;
        let mut link2 = 0;
        for i in 0..4 {
            let a = from_link[i];
            if a==0 || a == previous || a ==  current.0 || a == current.2 {
                continue;
            }
            link1 = a;
        }
        let to_link = self.0[&link1];
        'neighboor_loop: for i in 0..4 {
            let a = to_link[i];
            if a==current.1 {
                continue;
            }
            for j in 0..4 {
                if a == self.0[&current.0][j] {
                    link0 = a;
                    continue 'neighboor_loop;
                }
            }
            for j in 0..4 {
                if a == self.0[&current.2][j] {
                    link2 = a;
                    continue 'neighboor_loop;
                }
            }
        }
        eprintln!("-> {:?}", (link0,link1,link2));
        (link0,link1,link2)
    }
}


pub fn parse(input:String) -> Connectom {
    let mut map = Connectom::new();
    for line in input.lines() {
        let (left_node,right_nodes) = line.split_once("-").unwrap();
        let left:usize = left_node.parse().unwrap();
        let mut right_itt = right_nodes.split(",").into_iter();
        while let Some(val) = right_itt.next() {
            let right = val.parse().unwrap();
            map.link(left,right);
        }
    }

    return map;
}



pub fn part1(links:&Connectom) -> String {
    // proposed algorithm : 
    // 1. find a corner 
    let corner_id = links.find_corner();
    // 2. go throw the two border counting elements to find the other corners
    let (left,right) = (links.0[&corner_id][0],links.0[&corner_id][1]);
    let mut middle_left = links.get_border_middle(corner_id, left);
    let mut previous_left = 0;
    let mut middle_right = links.get_border_middle(corner_id, right);
    let mut previous_right = 0;
    while middle_left.1 != middle_right.1 {
        let save_previous = middle_left.1;
        middle_left = links.go_through_center(previous_left, middle_left);
        previous_left = save_previous;
        let save_previous = middle_right.1;
        middle_right = links.go_through_center(previous_right, middle_right);
        previous_right = save_previous;
    }
    
    eprintln!("middle_left {:?}, middle_right {:?}", middle_left, middle_right);
    return middle_right.1.to_string()
}

pub fn part2(_input:&Connectom) -> String {
    // starting from corner (0,0) set coordinate for each point
    // find offset and inversions to apply 
    // find 2026 coordinate
    return "2".to_string()
}
