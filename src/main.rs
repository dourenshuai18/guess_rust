use rand::Rng;
use std::cmp::Ordering;
use std::io;
fn main() {
    println!("猜数游戏");
    let secret_num = rand::thread_rng().gen_range(0..111);
    // println!("正确答案是:{secret_num}");
    loop {
        let mut guess = String::new();
        io::stdin().read_line(&mut guess).expect("无法读取");
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        match guess.cmp(&secret_num) {
            Ordering::Less => println!("small!"),
            Ordering::Greater => println!("big!"),
            Ordering::Equal => {
                println!("win!");
                break;
            }
        }
    }
}
