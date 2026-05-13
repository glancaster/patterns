#![allow(unused)]
// Simple Structure for Builder Pattern

#[derive(Debug)]
struct Foo {
    a: usize,
    b: String,
    c: Option<bool>,
}

impl Foo {
    fn builder() -> FooBuilder {
        FooBuilder::default()
    }
}

#[derive(Debug, Default)]
struct FooBuilder {
    a: usize,
    b: String,
    c: Option<bool>,
}

impl FooBuilder {
    fn new(a: usize, b: String) -> FooBuilder {
        FooBuilder { a, b, c: None }
    }

    fn set_c(mut self, c: bool) -> FooBuilder {
        self.c = Some(c);
        self
    }

    fn build(self) -> Foo {
        Foo {
            a: self.a,
            b: self.b,
            c: self.c,
        }
    }
}

fn main() {
    let foo = FooBuilder::new(2, "bar".to_string()).set_c(true).build();
    println!("Built {:#?}", foo);
}
