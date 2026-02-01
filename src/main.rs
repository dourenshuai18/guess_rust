fn main() {

    let s1 = String::from("尼");
    let s2 = String::from("好");
    let s3= String::from("啊");
    let s = format!("{}-{}-{}",s1,s2,s3);

    println!("{}",&s[0..3]);
    for b in s.bytes() {
        println!("{}",b);
    }
    for c in s.chars() {
        println!("{}",c);
    }
}
