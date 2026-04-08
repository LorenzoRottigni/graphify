use std::any::Any;
use std::rc::Rc;
use std::cell::RefCell;

/// Trait to unify heterogeneous nodes
trait AnyNode {
    fn run_any(&self) -> Box<dyn Any>;
}

/// Typed node with memoization
struct Node<T> {
    dependencies: Vec<Rc<dyn AnyNode>>,
    executable: Box<dyn Fn(Vec<Box<dyn Any>>) -> T>,
    cached_result: RefCell<Option<T>>,
}

impl<T: 'static + Clone> Node<T> {
    /// Create a new Node
    fn new(
        dependencies: Vec<Rc<dyn AnyNode>>,
        executable: Box<dyn Fn(Vec<Box<dyn Any>>) -> T>,
    ) -> Rc<Self> {
        Rc::new(Node {
            dependencies,
            executable,
            cached_result: RefCell::new(None),
        })
    }

    /// Run the node and return typed result
    fn run(&self) -> T {
        // Return cached result if available
        if let Some(result) = self.cached_result.borrow().as_ref() {
            return result.clone();
        }

        // Run dependencies
        let dep_results: Vec<Box<dyn Any>> = self.dependencies
            .iter()
            .map(|d| d.run_any())
            .collect();

        let result = (self.executable)(dep_results);
        *self.cached_result.borrow_mut() = Some(result.clone());
        result
    }
}

/// Implement AnyNode for all Node<T>
impl<T: 'static + Clone> AnyNode for Node<T> {
    fn run_any(&self) -> Box<dyn Any> {
        Box::new(self.run())
    }
}

fn main() {
    // Leaf node: vector of numbers
    let numbers_node = Node::new(
        Vec::new(),
        Box::new(|_deps| vec![1, 2, 3, 4, 5])
    );

    // Leaf node: a "random" number
    let random_node = Node::new(
        Vec::new(),
        Box::new(|_deps| 42)
    );

    // Node: sum of numbers
    let sum_node = Node::new(
        vec![numbers_node.clone()],
        Box::new(|deps| {
            let numbers = deps[0].downcast_ref::<Vec<i32>>().unwrap();
            numbers.iter().sum::<i32>()
        })
    );

    // Node: sum + random offset
    let offset_node = Node::new(
        vec![sum_node.clone(), random_node.clone()],
        Box::new(|deps| {
            let sum = deps[0].downcast_ref::<i32>().unwrap();
            let rand = deps[1].downcast_ref::<i32>().unwrap();
            sum + rand
        })
    );

    // Terminal node: print the result
    let print_node = Node::new(
        vec![offset_node.clone()],
        Box::new(|deps| {
            let total = deps[0].downcast_ref::<i32>().unwrap();
            println!("The total sum + random offset is {}", total);
        })
    );

    // Execute the DAG starting from the terminal node
    print_node.run();
}