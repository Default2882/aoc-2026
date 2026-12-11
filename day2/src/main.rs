use std::{collections::HashMap, error::Error, io::{self}};

fn main() -> Result<(), Box<dyn Error>> {
    // Part 1
    // let moves = ['r', 'o', 'y', 'g', 'b', 'v'];
    // let mut buffer = String::new();
    // io::stdin().read_line(&mut buffer)?;

    
    // let mut count: u32 = 0;
    // let mut index: u8 = 0;

    // for c in buffer.trim().chars() {
    //     index += 1;
    //     index = index % moves.len() as u8;
    //     count += 1;
    //     while !c.eq(&moves[index as usize]) {
    //         index += 1;
    //         count += 1;
    //         index = index % moves.len() as u8;
    //         println!("{}, {}, {}", &moves[index as usize], c, count);
    //     }
    // }

    // print!("{}", count);

    // Part 2
    let moves = HashMap::from([
        ('r', ['r', 'v', 'b', 'g', 'y', 'o']),
        ('o', ['o', 'r', 'v', 'b', 'g', 'y']),
        ('y', ['y', 'o', 'r', 'v', 'b', 'g']),
        ('g', ['g', 'y', 'o', 'r', 'v', 'b']),
        ('b', ['b', 'g', 'y', 'o', 'r', 'v']),
        ('v', ['v', 'b', 'g', 'y', 'o', 'r']),
    ]);

    let mut buffer = String::new();
    io::stdin().read_line(&mut buffer)?;
    let mut counter: HashMap<char, u32> = HashMap::new();
    for c in buffer.trim().chars() {
        match counter.get(&c) {
            Some(v) => counter.insert(c, v + 1),
            None => counter.insert(c, 1)
        };
    }

    println!("{:#?}", counter);
    let mut ans = 0;
    let mut current_ch = 'r';

    while counter.len() > 0 {
        for (index, next_best_char) in moves.get(&current_ch).unwrap().iter().enumerate() {
            if counter.contains_key(next_best_char) && *counter.get(next_best_char).unwrap() > 0 {
                println!("current_ch - {}, next_best_char - {}, ans - {}, counter - {:?}", current_ch, next_best_char, ans, counter);
                let count = counter.get_mut(next_best_char).unwrap();

                if index == 0 {
                    ans += (6 - index as u32) * (*count);
                    *count = 0;
                    counter.remove(next_best_char);
                } else {
                    ans += (6 - index as u32);
                    *count -= 1;
                    current_ch = *next_best_char;

                    if *count == 0 {
                        counter.remove(next_best_char);
                    }

                    break;
                }
            }
        }
    }

    println!("{}", ans);

    Ok(())
}
