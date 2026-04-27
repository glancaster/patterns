// Simple Implementation of Factory Method

trait Room {
    fn build(&self);
}

trait Maze {
    // Factory Method
    fn create() -> Box<dyn Room>;
}

struct NormalRoom;

impl Room for NormalRoom {
    fn build(&self) {
        println!("Building Normal Room")
    }
}

struct NormalMaze;

impl Maze for NormalMaze {
    fn create() -> Box<dyn Room> {
        Box::new(NormalRoom)
    }
}
struct FancyRoom;

impl Room for FancyRoom {
    fn build(&self) {
        println!("Building Fancy Room")
    }
}

struct FancyMaze;

impl Maze for FancyMaze {
    fn create() -> Box<dyn Room> {
        Box::new(FancyRoom)
    }
}

fn main() {
    let maze = FancyMaze::create();
    maze.build();
    let maze = NormalMaze::create();
    maze.build();
}
