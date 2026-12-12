use std::{error::Error, io::{self}, cmp::min};

const LETTERS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

// fn match_pattern(pattern: &Vec<char>, barcode: &Vec<char>) -> bool {
//     let mut good = true;
//     let mut pattern_index = 0;

//     for i in 0..barcode.len() {
//         // println!("pattern char: {}, barcode char: {}", pattern[pattern_index], barcode[i]);
//         if pattern[pattern_index] != barcode[i] && barcode[i] != '?' {
//             good = false;
//             break;
//         }
//         pattern_index += 1;
//         pattern_index = pattern_index % pattern.len();
//     }

//     good
// }

// fn solve(pattern: &mut Vec<char>, barcode: &mut Vec<char>, index: usize) -> i32 {
//     // we try to check if pattern satisfies the barcode
//     // if not we build a new pattern and then recurse over the barcode
//     // println!("pattern: {:?}, barcode: {:?}, index: {}", pattern, barcode, index);

//     if match_pattern(pattern, barcode) {
//         // println!("Found a valid patter: {:?} with len: {}", pattern, pattern.len());
//         return pattern.len() as i32;
//     }

//     let mut ans = i32::MAX;

//     if index >= barcode.len() {
//         return ans;
//     }

//     if barcode[index] == '?' {
//         for letter in LETTERS.iter() {
//             pattern.push(*letter);
//             barcode[index] = *letter;
//             ans = min(ans, solve(pattern, barcode, index + 1));
//             pattern.pop();
//             barcode[index] = '?';
//         }
//     } else {
//         pattern.push(barcode[index]);
//         ans = min(ans, solve(pattern, barcode, index + 1));
//         pattern.pop();
//     }

//     ans
// }

// fn main() -> Result<(), Box<dyn Error>> {
//     let mut barcodes: Vec<Vec<char>> = Vec::new();
//     loop {
//         let mut buffer = String::new();
//         io::stdin().read_line(&mut buffer)?;

//         if buffer == "\n" {
//             break;
//         }

//         barcodes.push(buffer.trim().chars().collect());
//     }

//     // red (r), orange (o), yellow (y), green (g), blue (b), and violet (v).
//     // println!("{:#?}", barcodes);
//     // ??bg?v??
//     // 

//     // println!("{:?}", match_pattern(
//     //     &mut Vec::from([
//     //         'o', 'v', 'y', 'v', 'o'
//     //     ]), 
//     //     &mut Vec::from([
//     //         'o', '?', '?', 'v', '?', '?', '?', 'y'
//     //     ])
//     // ));

//     let mut tot = 0;

//     for barcode in barcodes.iter_mut() {
//         let mut ans = i32::MAX;
//         if barcode[0] == '?' {
//             for letter in LETTERS.iter() {
//                 barcode[0] = *letter;
//                 ans = min(ans, solve(&mut Vec::from([*letter]), barcode, 1));
//                 barcode[0] = '?';
//             }
//         } else {
//             ans = min(ans, solve(&mut Vec::from([barcode[0]]), barcode, 1));
//         }

//         println!("barcode: {:?}, ans: {}", barcode, ans);
//         tot += ans;
//     }

//     println!("total: {}", tot);
//     Ok(())
// }

fn main() -> Result<(), Box<dyn Error>> {
    let mut barcode: Vec<char> = Vec::new();
    loop {
        let mut buffer = String::new();
        io::stdin().read_line(&mut buffer)?;

        if buffer == "\n" {
            break;
        }

        let _ = buffer.trim().chars().map(|c| barcode.push(c)).collect::<Vec<_>>();
    }

    let barcode_len = barcode.len();

    for i in 1..=barcode_len + 1 {
        let mut current_pattern = vec!['?'; i];
        let mut valid = true;

        for (j, chr) in barcode.iter().enumerate() {
            if *chr == '?' {
                continue;
            } else if current_pattern[j % i] == '?' {
                current_pattern[j % i] = *chr;
            } else {
                if current_pattern[j % i] != *chr {
                    valid = false;
                    break;
                }
            }
        }

        if valid {
            println!("{}", i);
            break;
        }
    }
    
    Ok(())
}