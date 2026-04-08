use std::rc::Rc;
use std::cell::RefCell;
use std::time::Instant;

// Leaf node trait
trait Node<T> {
    fn run(&self) -> T;
}

// ---------------- Leaf Nodes ----------------

struct Leaf<T, F: Fn() -> T> {
    executable: F,
    cached_result: RefCell<Option<T>>,
}

impl<T: Clone, F: Fn() -> T> Leaf<T, F> {
    fn new(executable: F) -> Rc<Self> {
        Rc::new(Leaf {
            executable,
            cached_result: RefCell::new(None),
        })
    }
}

impl<T: Clone, F: Fn() -> T> Node<T> for Leaf<T, F> {
    fn run(&self) -> T {
        if let Some(result) = self.cached_result.borrow().as_ref() {
            return result.clone();
        }
        let result = (self.executable)();
        *self.cached_result.borrow_mut() = Some(result.clone());
        result
    }
}

// ---------------- Internal Nodes ----------------

struct InternalNode<A, T, F: Fn(&A) -> T> {
    dep: Rc<dyn Node<A>>,
    executable: F,
    cached_result: RefCell<Option<T>>,
}

impl<A: Clone, T: Clone, F: Fn(&A) -> T> InternalNode<A, T, F> {
    fn new(dep: Rc<dyn Node<A>>, executable: F) -> Rc<Self> {
        Rc::new(InternalNode {
            dep,
            executable,
            cached_result: RefCell::new(None),
        })
    }
}

impl<A: Clone, T: Clone, F: Fn(&A) -> T> Node<T> for InternalNode<A, T, F> {
    fn run(&self) -> T {
        if let Some(result) = self.cached_result.borrow().as_ref() {
            return result.clone();
        }
        let dep_result = self.dep.run();
        let result = (self.executable)(&dep_result);
        *self.cached_result.borrow_mut() = Some(result.clone());
        result
    }
}

// ---------------- Two-Input Nodes ----------------

struct InternalNode2<A, B, T, F: Fn(&A, &B) -> T> {
    dep_a: Rc<dyn Node<A>>,
    dep_b: Rc<dyn Node<B>>,
    executable: F,
    cached_result: RefCell<Option<T>>,
}

impl<A: Clone, B: Clone, T: Clone, F: Fn(&A, &B) -> T> InternalNode2<A, B, T, F> {
    fn new(dep_a: Rc<dyn Node<A>>, dep_b: Rc<dyn Node<B>>, executable: F) -> Rc<Self> {
        Rc::new(InternalNode2 {
            dep_a,
            dep_b,
            executable,
            cached_result: RefCell::new(None),
        })
    }
}

impl<A: Clone, B: Clone, T: Clone, F: Fn(&A, &B) -> T> Node<T> for InternalNode2<A, B, T, F> {
    fn run(&self) -> T {
        if let Some(result) = self.cached_result.borrow().as_ref() {
            return result.clone();
        }
        let a = self.dep_a.run();
        let b = self.dep_b.run();
        let result = (self.executable)(&a, &b);
        *self.cached_result.borrow_mut() = Some(result.clone());
        result
    }
}

// ---------------- Main ----------------

fn main() {
    // --- DAG Version ---
    let start_dag = Instant::now();

    let numbers_node = Leaf::new(|| vec![1, 2, 3, 4, 5]);
    let random_node = Leaf::new(|| 42);

    let sum_node = InternalNode::new(numbers_node.clone(), |numbers: &Vec<i32>| {
        numbers.iter().sum::<i32>()
    });

    let offset_node =
        InternalNode2::new(sum_node.clone(), random_node.clone(), |sum, rand| sum + rand);

    let print_node = InternalNode::new(offset_node.clone(), |total: &i32| {
        println!("DAG result: {}", total);
        *total
    });

    print_node.run();
    let elapsed_dag = start_dag.elapsed();
    println!("DAG execution took: {:?}", elapsed_dag);

    // --- Normal Version ---
    let start_normal = Instant::now();
    let numbers = vec![1, 2, 3, 4, 5];
    let sum: i32 = numbers.iter().sum();
    let random = 42;
    let total = sum + random;
    println!("Normal result: {}", total);
    let elapsed_normal = start_normal.elapsed();
    println!("Normal execution took: {:?}", elapsed_normal);
}