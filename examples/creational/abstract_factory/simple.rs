// Simple Abstract Factory

trait Paint {
    fn draw(&self);
}

trait PaintFactory {
    fn create_paint(&self) -> Box<dyn Paint>;
}

struct Blue;

impl Paint for Blue {
    fn draw(&self) {
        println!("Draw Blue")
    }
}

struct BlueFactory;

impl PaintFactory for BlueFactory {
    fn create_paint(&self) -> Box<dyn Paint> {
        return Box::new(Blue);
    }
}
struct Green;

impl Paint for Green {
    fn draw(&self) {
        println!("Draw Green")
    }
}

struct GreenFactory;

impl PaintFactory for GreenFactory {
    fn create_paint(&self) -> Box<dyn Paint> {
        return Box::new(Green);
    }
}

fn brush(factory: impl PaintFactory) {
    let paint = factory.create_paint();
    paint.draw();
}

fn main() {
    brush(BlueFactory);
    brush(GreenFactory);
}
