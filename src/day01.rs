use std::collections::HashMap;

struct Count {
    id: i32,
    count: i32,
}

pub fn run() -> i32 {
    let input = std::fs::read_to_string("data/day01.txt");

    let mut counts: HashMap<i32, i32> = HashMap::new();

    if input.is_ok() {
        for line in input.unwrap().split('\n') {
            let result = line.parse();
            if result.is_ok() {
                let current: i32 = result.unwrap();
                if counts.contains_key(&current) {
                    counts.insert(current, counts.get(&current).unwrap() + 1);
                } else {
                    counts.insert(current, 1);
                }
                // println!("{}", current)
            }
        }

        let mut vec_counts: Vec<Count> = Vec::new();

        for (k, v) in counts.iter() {
            vec_counts.push(Count{id: *k, count: *v});
        }

        vec_counts.sort_by(|a, b| b.count.cmp(&a.count));
        let top_counts = &vec_counts[0..3];

        let mut multiply_result: i32 = 1;
        for c in top_counts {
            // println!("{}:{}", c.id, c.count);
            multiply_result *= c.id;
        }

        return multiply_result;
    } else {
        return -1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day01() {
        let result = run();
        println!("{}", result);
        assert_eq!(result, 558775350);
    }
}
