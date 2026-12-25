fn mandelbrot_sum(width: i32, height: i32, max_iter: i32) -> i64 {
    let mut total: i64 = 0;
    let w = width as f64;
    let h = height as f64;

    for py in 0..height {
        let ci = ((py as f64) / h) * 2.0 - 1.0;
        for px in 0..width {
            let cr = ((px as f64) / w) * 3.0 - 2.0;
            let mut zr = 0.0;
            let mut zi = 0.0;
            let mut iter = 0;
            while iter < max_iter {
                let zr2 = zr * zr;
                let zi2 = zi * zi;
                if zr2 + zi2 > 4.0 {
                    break;
                }
                zi = 2.0 * zr * zi + ci;
                zr = zr2 - zi2 + cr;
                iter += 1;
            }
            total += iter as i64;
        }
    }
    total
}

fn main() {
    let res = mandelbrot_sum(1000, 1000, 200);
    println!("{}", res);
}
