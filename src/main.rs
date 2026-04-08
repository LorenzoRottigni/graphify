use std::rc::Rc;
use std::any::Any;

struct Node {
    dependencies: Vec<Rc<Node>>,
    executable: Box<dyn Fn(Vec<Box<dyn Any>>) -> Box<dyn Any>>,
}

impl Node {
    fn new(
        dependencies: Vec<Rc<Node>>,
        executable: Box<dyn Fn(Vec<Box<dyn Any>>) -> Box<dyn Any>>
    ) -> Rc<Self> {
        Rc::new(Node { dependencies, executable })
    }

    fn run(&self) -> Box<dyn Any> {
        let dep_results: Vec<Box<dyn Any>> = self.dependencies.iter()
            .map(|d| d.run())
            .collect();

        (self.executable)(dep_results)
    }
}

fn main() {
    let get_random_number_node = Node::new(
        Vec::new(),
        Box::new(|_deps| {
            Box::new(42)
        })
    );

    let numbers_node = Node::new(
        Vec::new(),
        Box::new(|_deps| {
            Box::new(vec![1, 2, 3, 4, 5])
        })
    );

    let sum_node = Node::new(
        vec![numbers_node],
        Box::new(|deps| {
            let numbers = deps[0].downcast_ref::<Vec<i32>>().unwrap();
            let sum: i32 = numbers.iter().sum();
            Box::new(sum)
        })
    );

    let random_offset_node = Node::new(
        vec![sum_node, get_random_number_node],
        Box::new(|deps| {
            let sum = deps[0].downcast_ref::<i32>().unwrap();
            let random_number = deps[1].downcast_ref::<i32>().unwrap();
            Box::new(*random_number + sum)
        })
    );

    let print_node = Node::new(
        vec![random_offset_node],
        Box::new(|deps| {
            let sum = deps[0].downcast_ref::<i32>().unwrap();
            println!("The sum is: {}", sum);
            Box::new(())
        })
    );

    print_node.run();
}