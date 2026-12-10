use std::{collections::HashMap, error::Error, io};

fn main() -> Result<(), Box<dyn Error>> {
    let mut numbers: Vec<u32> = vec![];
    
    loop {
        let mut buffer = String::new();
        io::stdin().read_line(&mut buffer)?;
        if buffer == "\n" {
            break;
        }
        let num: u32 = buffer.trim().parse::<u32>()?;
        numbers.push(num);
    }

    // println!("{:#?}", numbers);

    let mut counter: HashMap<u32, u32> = HashMap::new();
    let _ = numbers.iter()
        .for_each(|v| if counter.contains_key(v) { 
            counter.insert(*v, counter.get(v).unwrap() + 1);
        } else { 
            counter.insert(*v, 1);
        });

    let mut counter_vec: Vec<(&u32, &u32)> = counter.iter().map(|(k, v)| (k, v)).collect();
    
    // part 1
    // counter_vec.sort_by(|a, b| b.1.cmp(a.1));
    counter_vec.sort_by(|a, b| a.1.cmp(b.1));

    print!("{:#?}", counter_vec.get(0).unwrap().0 * counter_vec.get(1).unwrap().0 * counter_vec.get(2).unwrap().0);
    
    Ok(())
}
