use std::{collections::HashMap, unreachable};

const SIZE:usize = 41;

const SMALL_REF:(usize,(usize,usize),(usize,usize),(usize,usize)) = (7,(11,20),(10,22),(12,20));
const LARGE_REF:(usize,(usize,usize),(usize,usize),(usize,usize)) = (2026,(47,30),(29,59),(56,35));

#[derive(Clone,Debug)]
pub struct Connectom {
    links:HashMap<usize, [usize;4]>,
    grid:[[usize;SIZE];SIZE],
    map:HashMap<usize,(usize,usize)>,
    size:usize,
}

pub struct PosCursor {
    previous:usize,
    current:usize,
    up:usize,
    down:usize
}

impl PosCursor {

    fn define_pos(connectom:&mut Connectom) {
        // starting from corner (0,0) set coordinate for each point
        // find offset and inversions to apply 
        // find 2026 coordinate
        let corner_id = connectom.find_corner();
        let corner_right = connectom.links[&corner_id][0];
        let corner_down = connectom.links[&corner_id][1];
        eprintln!("corner: {}, right: {}, down : {}", corner_id, corner_right, corner_down);
        let mut pos_cursor = PosCursor{previous: 0, current: corner_id, up: 0, down: corner_down };
        let mut ending_with_corner = true;
        connectom.set_pos(corner_id, (0,0));
        connectom.set_pos(corner_down, (0,1));
        let mut pos = (1,0);
        loop {
            eprintln!("before call to get_next :Currsor[prev: {}, curr: {}, up: {}, down: {}]", pos_cursor.previous, pos_cursor.current, pos_cursor.up, pos_cursor.down);
            pos_cursor = pos_cursor.get_next(&connectom);
            eprintln!("after  call to get_next :Currsor[prev: {}, curr: {}, up: {}, down: {}]", pos_cursor.previous, pos_cursor.current, pos_cursor.up, pos_cursor.down);
            let cr_id = &pos_cursor.current;
            connectom.set_pos(pos_cursor.current,pos);
            
            pos.0 += 1;
            // if end of the line
            if (ending_with_corner && connectom.links[cr_id][2] == 0) || (!ending_with_corner && connectom.links[cr_id][3] == 0) {
                if ending_with_corner && pos.1 > 0 {
                    break;
                }
                pos = (1, pos.1+1);
                // find down 
                let up = connectom.get_node_id((0, pos.1-1));
                let current = connectom.get_node_id((0, pos.1));
                let current_links = connectom.links[&current];
                let mut down = 0;
                eprintln!("links of {} => {:?} and up is {}", current, current_links, up);
                if current_links[2] == 0 {
                    ending_with_corner = true;
                } else {
                    ending_with_corner = false;
                    for i in 0..3 {
                        let a = current_links[i];
                        if a != up && connectom.links[&a][3] == 0 {
                            down = a;
                            break;
                        }
                    }
                    connectom.set_pos(down, (0,pos.1+1));
                }
                
                pos_cursor = PosCursor { previous: 0, current, up, down }
            }
        }
        connectom.size=pos.1;
    }

    fn get_next(&self, connectom:&Connectom) -> PosCursor {
        let curr_id = connectom.links[&self.current];
        let mut next_id = 0;
        let mut next_down = 0;
        let mut next_up = 0;
        // 1. find next between links 
        for i in 0..4 {
            let a= curr_id[i];
            // ignoring previous, up and down
            if a==0 || a==self.previous || a==self.up || a == self.down {
                continue;
            }
            next_id = a;
        }
        let next_links=connectom.links[&next_id];
        'ng_loop: for i in 0..4 {
            let a = next_links[i];
            if a == self.current {
                continue;
            }
            if self.up > 0 {
                for j in 0..4 {
                    let b = connectom.links[&self.up][j];
                    if b > 0 && a == b {
                        next_up = a;
                        continue 'ng_loop;
                    }
                }
            }

            if self.down > 0 {
                for j in 0..4 {
                    let b = connectom.links[&self.down][j];
                    if b > 0 && a == b {
                        next_down = a;
                        continue 'ng_loop;
                    }
                }            
            }

        }
        PosCursor { previous: self.current, current: next_id, up: next_up, down: next_down }
    }
}

impl Connectom {
    fn new() -> Connectom {
        Connectom{links:HashMap::new(),grid:[[0;SIZE];SIZE],map:HashMap::new(),size:0}
    }

    fn get_pos(&self, node_id:&usize) -> (usize,usize) {
        self.map.get(node_id).unwrap().clone()
    }

    fn get_node_id(&self, pos:(usize,usize)) -> usize {
        self.grid[pos.1][pos.0]
    }

    fn set_pos(&mut self, node_id:usize, pos:(usize,usize)) {
        eprintln!("Setting {} at ({},{})", node_id, pos.0, pos.1);
        self.grid[pos.1][pos.0] = node_id;
        self.map.insert(node_id, pos);
    }

    fn _init_grid(&mut self) {
        // 1. find corner (0,0)
        let o = self.find_corner();
        let mut from = o;
        let mut border = self.links[&o][0];
        self.grid[0][0] = o;
        self.map.insert(o, (0,0));
        self.grid[0][1] = border;
        self.map.insert(border, (0,1));
        let mut x = 2;
        while let Some(next_node) = self.find_next_border(from, border) {
            from = border;
            border = next_node;
            self.grid[0][x] = next_node;
            x+=1;
        }
        let mut init_up = o;
        let mut init_from = self.links[&o][1];
        x = 0;
        let mut y = 1;
        self.grid[y][x] = init_from;
        while let Some(init_down) = self.find_next_border(init_up, init_from) {
            let (mut up,mut from) = (init_up,init_from);
            let mut down = init_down;
            let mut previous = 0;
            loop {
                let next_tuple = self.go_through_center(previous, (up,from,down));
                x+=1;
                self.grid[y][x]=next_tuple.1;
                previous = from;
                (up,from,down) = next_tuple;
                if self.links[&next_tuple.1][3] == 0 {
                    // 
                    break;
                }
            }
            y +=1;
            x = 0;
            init_up = init_from;
            init_from = init_down;
            self.grid[y][x] = init_from;
        } 
        let mut border = if self.links[&init_from][0] == init_up { self.links[&init_from][1] } else { self.links[&init_from][0] } ;
        let mut from = init_from;
        while let Some(next_node) = self.find_next_border(from, border) {
            from = border;
            border = next_node;
            self.grid[y][x] = next_node;
            x+=1;
        }
    }

    fn unidir_link(&mut self, a:usize,b:usize) {
        if ! self.links.contains_key(&a) {
            self.links.insert(a, [0,0,0,0]);
        }
        let mut itt = 0;
        while self.links[&a][itt] > 0 {
            itt+=1;
        }
        self.links.get_mut(&a).unwrap()[itt] = b;
    }

    fn link(&mut self, a:usize, b:usize) {
        self.unidir_link(a,b);
        self.unidir_link(b,a);
    }

    fn is_corner(links:&[usize;4]) -> bool {
        links[2] == 0 && links[3] == 0 
    }

    fn find_corner(&self) -> usize {
        for (&id,links) in self.links.iter() {
            if Self::is_corner(links) {
                return id;
            }
        }
        unreachable!("Should never pass here");
    }

    fn find_next_border(&self, from:usize, to:usize) -> Option<usize> {
        let next_elem = self.links[&to];
        if next_elem[2] == 0 {
            return None;
        }
        for i in 0..3 {
            if next_elem[i] == from {
                continue;
            }
            if self.links[&next_elem[i]][3] > 0 {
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
        let from_link = self.links[&current.1];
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
        let to_link = self.links[&link1];
        'neighboor_loop: for i in 0..4 {
            let a = to_link[i];
            if a==current.1 {
                continue;
            }
            for j in 0..4 {
                if a == self.links[&current.0][j] {
                    link0 = a;
                    continue 'neighboor_loop;
                }
            }
            for j in 0..4 {
                if a == self.links[&current.2][j] {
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



pub fn part1(connectom:&Connectom) -> String {
    // proposed algorithm : 
    // 1. find a corner 
    let corner_id = connectom.find_corner();
    // 2. go throw the two border counting elements to find the other corners
    let (left,right) = (connectom.links[&corner_id][0],connectom.links[&corner_id][1]);
    let mut middle_left = connectom.get_border_middle(corner_id, left);
    let mut previous_left = 0;
    let mut middle_right = connectom.get_border_middle(corner_id, right);
    let mut previous_right = 0;
    while middle_left.1 != middle_right.1 {
        let save_previous = middle_left.1;
        middle_left = connectom.go_through_center(previous_left, middle_left);
        previous_left = save_previous;
        let save_previous = middle_right.1;
        middle_right = connectom.go_through_center(previous_right, middle_right);
        previous_right = save_previous;
    }
    
    eprintln!("middle_left {:?}, middle_right {:?}", middle_left, middle_right);
    return middle_right.1.to_string()
}
fn new_coord(old_coord:(usize,usize), offset:(usize,usize), switch_coord:bool) -> (usize, usize) {
    let new_coord = (old_coord.0 + offset.0, old_coord.1 + offset.1);
    if switch_coord {
        (new_coord.1,new_coord.0)
    } else {
        new_coord
    }
}

fn adapt(mode:u8, coord:(usize,usize), size:usize) -> (usize,usize) {
    let new_coord = match mode {
        0|4 => coord,
        1|5 => (size - coord.0, coord.1),
        2|6 => (coord.0, size - coord.1),
        3|7 => (size -coord.0, size - coord.1),
        _ => unreachable!("Should never pass here")
    };
    if mode < 4 {
        new_coord
    } else {
        (new_coord.1,new_coord.0)
    }
}

pub fn part2(c:&Connectom) -> String {
    let mut connectom = c.clone();
    let param = if connectom.links.len() < 10 { SMALL_REF } else { LARGE_REF };
    let searched_node = param.0;
    PosCursor::define_pos(&mut connectom);

    let pos = connectom.get_pos(&searched_node);
    let pos_1 = connectom.get_pos(&1);
    let pos_2 = connectom.get_pos(&2);
    let pos_3 = connectom.get_pos(&3);
    let mut selected_mode = 9;
    'mode_loop: for mode in 0..8 {
        let mut all_pos = [pos_1,pos_2,pos_3];
        let param_pos = [param.1,param.2,param.3];
        let mut delta= (0,0);
        for i in 0..3 {
            all_pos[i] = adapt(mode, all_pos[i], connectom.size);
            let new_delta = (param_pos[i].0  + connectom.size - all_pos[i].0, param_pos[i].1  + connectom.size - all_pos[i].1) ;
            if delta == (0,0) {
                delta = new_delta;
            } else if delta != new_delta {
                continue 'mode_loop;
            }
        }
        selected_mode = mode;
        break;
    }
    
    // pour chaque jeux de coordonnées ajustées calculer l'ecart à la position attendu 
    // verifi
    // x, y
    // size-x,y
    // x,size-y
    // size-x,size-y
    // les 4 précedent mais en switchant x et y
    let pos_1_adapt = adapt(selected_mode, pos_1, connectom.size);
    let offset = (param.1.0 - pos_1_adapt.0,param.1.1 - pos_1_adapt.1);
    let pos_final_without_offset = adapt(selected_mode, pos, connectom.size);
    let pos_final = (pos_final_without_offset.0 + offset.0, pos_final_without_offset.1 + offset.1);
    return format!("{},{}", pos_final.0, pos_final.1)
}
