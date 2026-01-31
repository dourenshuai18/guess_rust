mod front_of_house {
    pub mod hosting {
        pub fn f1() {}
    }
    mod serving {
        fn f2() {}
    }
}
pub fn eat() {
    crate::front_of_house::hosting::f1();
}
