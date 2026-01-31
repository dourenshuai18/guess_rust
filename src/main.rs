#[derive(Debug)]
enum IPAddrkind {
    V4,
    V6,
    V8,
    V10
}
impl IPAddrkind {
    fn connect(&self) {
        println!("Connecting to {:?}...", self);
    }
}
fn main() {
    let four = IPAddrkind::V4;
    let six = IPAddrkind::V6;
    let ten = IPAddrkind::V10;

    let res = match ten {
        IPAddrkind::V4 => 1,
        IPAddrkind::V6 => 2,
        _ => 3
    };
    four.connect();
    six.connect();
    println!("{}", res);

    let x = 12u8;
    let y: Option<u8> = Some(3);
    let s = x + y.unwrap();
    println!("{}+{}=={}",x,y.unwrap(),s);
}
