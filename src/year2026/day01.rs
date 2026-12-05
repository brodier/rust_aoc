use crate::utils::common::parse_usize;

pub fn parse(input:String) -> Vec<usize> {
        parse_usize(&input)
}

fn analyse(list:&Vec<usize>) -> (Vec<&usize>,Vec<usize>) {
    let mut type_id = Vec::new();
    let mut type_count:Vec<usize> = Vec::new();

    for i in list {
        let mut type_id_idx:usize = type_id.len(); 
        for (idx, &type_id) in type_id.iter().enumerate() {
            if type_id == i {
                type_id_idx = idx;
                break;
            }
        }
        if type_id_idx == type_id.len() {
            type_id_idx = type_id.len();
            type_id.push(i);
            type_count.push(0);
        }
        type_count[type_id_idx] += 1;
        while type_id_idx > 0 && type_count[type_id_idx-1] < type_count[type_id_idx] {
            type_id.swap(type_id_idx, type_id_idx-1);
            type_count.swap(type_id_idx, type_id_idx-1);
            type_id_idx -= 1;
        }
    }
    (type_id,type_count)    
}

pub fn part1(list:&Vec<usize>) -> String {
    let (type_id,_) = analyse(list);
    (type_id[0] * type_id[1] * type_id[2]).to_string()
}

pub fn part2(list:&Vec<usize>) -> String {
    let (type_id,_) = analyse(list);
    let last_idx = type_id.len() - 1;
    (type_id[last_idx] * type_id[last_idx-1] * type_id[last_idx-2]).to_string()
}
