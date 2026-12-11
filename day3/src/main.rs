use std::{error::Error, io};
use std::cmp::max;

fn valid_point(n: usize, m: usize, point: (usize, usize)) -> bool {
    if 0 <= point.0 && point.0 < n && 0 <= point.1 && point.1 < m {
        true
    } else {
        false
    }
}

fn count_squares(n: usize, m: usize, grid: &Vec<Vec<u8>>, size: usize) -> i32 {
    let mut count = 0;

    for i in 0..n {
        for j in 0..m {
            // let current = grid[i][j];
            // if i + size - 1 < n && j + size - 1 < m {
            //     let bottom = i + size - 1;
            //     let right = j + size - 1;

            //     if current == b'#' &&
            //         current == grid[bottom][j] && 
            //         current == grid[i][right] && 
            //         current == grid[bottom][right] 
            //     {
            //         // println!("i {}, j {}, bottom {}, right {} size {}", i, j, bottom, right, size);
            //         count += 1;
            //     }
            // }

            // part 2
            for rot in 0..size - 1 {
                let p1 = (i, j + rot);
                let p2 = (i + rot, j + size - 1);
                let p3 = (i + size - 1 - rot, j);
                let p4 = (i + size - 1, j + size - 1 - rot);
                
                if valid_point(n, m, p1) && valid_point(n, m, p2) && valid_point(n, m, p3) && valid_point(n, m, p4) {
                        if grid[p1.0][p1.1] == b'#' &&
                            grid[p1.0][p1.1] == grid[p2.0][p2.1] && 
                            grid[p1.0][p1.1] == grid[p3.0][p3.1] && 
                            grid[p1.0][p1.1] == grid[p4.0][p4.1] 
                        {
                            println!("{:?}, {:?}, {:?}, {:?}", p1, p2, p3, p4);
                            count += 1;
                        }
                    }
                }

        }
    }

    println!("size: {}, count: {}", size, count);
    count
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut grid: Vec<String> = Vec::new();

    loop {
        let mut buffer = String::new();
        io::stdin().read_line(&mut buffer)?;
        if buffer == "\n" {
            break;
        }

        grid.push(buffer.trim().to_owned());
    }

    let grid: Vec<Vec<u8>> = grid.iter().map(|row| row.as_bytes().to_vec()).collect();

    // println!("{:#?}", grid);

    let n = grid.len();
    let m = grid.first().unwrap().len();

    let mut ans = 0;

    for s in 2..=max(n, m) {
        ans += count_squares(n, m, &grid, s);
    }

    println!("{}", ans);
    Ok(())
}
