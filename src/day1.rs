use std::{collections::HashMap, fs};

// Werte
const IDS: &'static str = include_str!("../inputs/day1.txt");

fn get_top_3_product() -> i32 {
    let id_iter = IDS.split_whitespace();

    let mut counts: HashMap<&str, usize> = HashMap::new();
    for id in id_iter {
        let count = counts.entry(id).or_insert(0);
        *count += 1;
    }

    let mut counts_vec: Vec<_> = counts.iter().collect();

    counts_vec.sort_by(|a, b| b.1.cmp(a.1));

    let top_ids = &counts_vec[0..3];
    let mut mult_top_ids: i32 = 0;
    for top_id in top_ids {
        if mult_top_ids == 0 {
            mult_top_ids += (*top_id.0).parse::<i32>().unwrap()
        } else {
            mult_top_ids *= (*top_id.0).parse::<i32>().unwrap()
        }
    }
    mult_top_ids
}

fn get_last_3_product() -> i32 {
    let id_iter = IDS.split_whitespace();

    let mut counts: HashMap<&str, usize> = HashMap::new();
    for id in id_iter {
        let count = counts.entry(id).or_insert(0);
        *count += 1;
    }

    let mut counts_vec: Vec<_> = counts.iter().collect();

    counts_vec.sort_by(|a, b| a.1.cmp(b.1));
    let top_ids = &counts_vec[0..3];
    let mut mult_top_ids: i32 = 0;
    for top_id in top_ids {
        if mult_top_ids == 0 {
            mult_top_ids += (*top_id.0).parse::<i32>().unwrap()
        } else {
            mult_top_ids *= (*top_id.0).parse::<i32>().unwrap()
        }
    }

    mult_top_ids
}

// region: helper

pub fn run_day(mode: String) {
    println!("{}", mode);
    match mode.as_str() {
        "top" => println!("The product of the top 3 ids is {}", get_top_3_product()),
        "last" => println!("The product of the top 3 ids is {}", get_last_3_product()),
        _ => println!("Enter either 'top' or 'last'"),
    };
}
// endregion
