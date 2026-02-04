#[derive(Debug)]
struct Point<T, U> {
    x: T,
    y: U,
}
impl<T, U> Point<T, U> {
    fn mixup<V, W>(self, other: Point<V, W>) -> Point<T, W> {
        Point {
            x: self.x,
            y: other.y,
        }
    }
}

use guess::{NewArticle, Summary, notify};
fn main() {
    let v = vec![String::from("hello"),String::from("world")];
    println!("lagest是{}", lagest(&v));
    let p1 = Point { x: 5, y: 4 };
    let p2 = Point { x: 4, y: "c" };

    let p3 = p1.mixup(p2);
    println!("{:?}", p3);

    let new_article = NewArticle::new();
    println!("{}", new_article.summarize());
    notify(new_article);
}

fn lagest<T:PartialOrd+Clone>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > &largest {
            largest = item;
        }
    }
    largest
}
